//! ファイル名らしい文字列リテラルが2つ以上のファイルに書かれていないかの検査。
//! 受け取るのは無し、返すのは重複した文字列の違反一覧である。走査するファイルの範囲は`scan_scope`が持つ。
//!
//! 同じファイル名を2箇所へ書くと、片方だけを直した食い違いが実行するまで出ない。しかも文字列が合っている
//! 限り両方とも動くため、複製が増えても誰も困らないまま増え続ける。ここが機械的に止める。
//!
//! 違反として数えるのは箇所でなくファイルである。同じファイルの中で同じ名前が複数回出るのは、1つの持ち場の
//! 中での繰り返しであり、片方だけを直す食い違いが起こらない。ただし出現そのものは1つ残らず集める。
//! 許可の規則が「ほかの出現が全部ビルド成果物の取り込みか」を見るため、同じファイルの2つ目以降を
//! 落とすと、取り込みの後ろに書いた別の用途の出現が判定から消える。
//! 自分で検査の対象を名指しする台帳は数から外す。どのファイルを外したかは`self_reference`が1件ずつ持つ。

mod allowance;
mod builtin_include_bytes;
#[cfg(test)]
mod builtin_include_bytes_tests;
mod extract;
mod include_bytes_argument;
mod scan_scope;
mod self_reference;
mod tally;
mod test_item_skip;
#[cfg(test)]
mod tests;
#[path = "duplicate_file_literal/モジュールのファイルを指す属性.rs"]
mod モジュールのファイルを指す属性;

use super::リポジトリの中のソースの読み手の定義::リポジトリの中のソースの読み手;
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::error::規約検査Error;
use super::source_lexing;
use super::violation::違反;
use tally::検査の集計;

pub fn try_全ファイルを検査する(読み手: &リポジトリの中のソースの読み手) -> Result<Vec<違反>, 規約検査Error> {
    let リポジトリ = 読み手.リポジトリ();
    let ファイル一覧 = scan_scope::try_走査するファイル一覧を集める(リポジトリ)?;
    let mut 集計 = 検査の集計::new();
    for (文字列, 出現箇所一覧) in try_出現箇所を集める(読み手, &ファイル一覧)? {
        集計.文字列1つを見る(&文字列, &出現箇所一覧);
    }
    let mut 違反一覧 = 集計.into違反一覧();
    違反一覧.extend(builtin_include_bytes::try_全ファイルを検査する(読み手, &ファイル一覧)?);
    違反一覧.extend(self_reference::try_一覧の陳腐化を検査する(読み手)?);
    Ok(違反一覧)
}

pub(super) struct 出現箇所 {
    pub(super) パス: PathBuf,
    pub(super) 行番号: usize,
    pub(super) 取り込みの引数か: bool,                          // `include_bytes!`の引数の中に在るか。ビルド時に焼いた成果物の取り込みかの判定に使う
    pub(super) モジュールの宣言が指すファイル: Option<PathBuf>, // `#[path]`の値なら、宣言元の置き場から解いたファイル
}

fn try_出現箇所を集める(読み手: &リポジトリの中のソースの読み手, ファイル一覧: &[PathBuf]) -> Result<BTreeMap<String, Vec<出現箇所>>, 規約検査Error> {
    let mut 出現表: BTreeMap<String, Vec<出現箇所>> = BTreeMap::new();
    for パス in ファイル一覧 {
        let 内容 = 読み手.try_読む(パス)?;
        for (文字列, 行番号, 取り込みの引数か, 属性の値) in ファイル内の出現を集める(&内容) {
            出現表.entry(文字列).or_default().push(出現箇所 {
                パス: パス.to_path_buf(),
                行番号,
                取り込みの引数か,
                モジュールの宣言が指すファイル: 属性の値.map(|値| モジュールのファイルを指す属性::指すファイルを解く(パス, &値)),
            });
        }
    }
    Ok(出現表)
}

/// 1ファイルの中のファイル名らしい文字列を、1つ残らず集める。`#[cfg(test)]`の付いた項目の中は数えない。
/// 試験の入力として作る名前が正本を持たないためである。4つ目は、モジュールの宣言の`#[path]`の値なら、その値である。
fn ファイル内の出現を集める(内容: &str) -> Vec<(String, usize, bool, Option<String>)> {
    let 試験の範囲一覧 = test_item_skip::試験の項目の行範囲一覧(内容);
    let 断片一覧 = source_lexing::字句へ分ける(内容);
    let 取り込みの区間一覧 = include_bytes_argument::取り込みの引数の区間一覧(&断片一覧);
    断片一覧
        .iter()
        .enumerate()
        .filter(|(_, 断片)| 断片.区分 == source_lexing::字句の区分::文字列リテラル)
        .filter(|(_, 断片)| !test_item_skip::範囲の中の行か(&試験の範囲一覧, 断片.開始行) && extract::特定のファイルを指すか(&断片.中身))
        .map(|(添字, 断片)| {
            let 属性の値 = モジュールのファイルを指す属性::属性の値か(&断片一覧, 添字).then(|| 断片.中身.clone());
            (extract::ファイル名の部分(&断片.中身), 断片.開始行, include_bytes_argument::区間の中か(&取り込みの区間一覧, 断片.開始位置), 属性の値)
        })
        .collect()
}
