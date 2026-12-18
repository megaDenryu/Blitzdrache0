//! @explain @external @contract @purpose @see 標準ライブラリを動的に取り込む指定の検査。ワークスペースの cargo の設定とワークスペースの宣言(プロファイルを書く)に、rustc の `prefer-dynamic` の指定が無いことを確かめる。
//! 受け取るのはリポジトリの中のソースの読み手、返すのは違反と検査した件数の報告か、ファイルを読めなかった理由である。
//!
//! 開発中のビルドだけが `-C prefer-dynamic` で組む。この指定がワークスペースの設定やプロファイルに書かれると、本番のビルドの標準ライブラリがDLLになる。
//! 読むのはファイルだけであり、ビルドを組まないため conform で検査できる。人の手で利用者のホームの cargo の設定へ書いた場合は、この検査は見ない。
//! 行の `#` から後ろは注釈として読まない。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.5

use std::path::Path;

use super::error::規約検査Error;
use super::report::検査の報告;
use super::violation::違反;
use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use super::検査した件数の報告::検査した件数;

const 禁じる指定: &str = "prefer-dynamic";

pub fn try_ワークスペースの設定を検査する(読み手: &リポジトリの中のソースの読み手) -> Result<検査の報告, 規約検査Error> {
    let リポジトリ = 読み手.リポジトリ();
    let 設定ファイルlist = [リポジトリ.cargo設定フォルダー().設定(), リポジトリ.ワークスペースの宣言()];
    let mut 違反list = Vec::new();
    for ファイル in &設定ファイルlist {
        let 内容 = 読み手.try_宣言したファイルを読む(ファイル)?;
        違反list.extend(find禁じる指定を含む行(&読み手.表記(ファイル), &内容));
    }
    Ok(検査の報告::new(違反list, Vec::new()).検査した件数を足す(検査した件数::new(format!("{禁じる指定}の指定を探した、ワークスペースの cargo の設定とワークスペースの宣言"), 設定ファイルlist.len())))
}

fn find禁じる指定を含む行(表記: &Path, 内容: &str) -> Vec<違反> {
    内容
        .lines()
        .enumerate()
        .filter(|(_, 行)| 行.split('#').next().is_some_and(|本文| 本文.contains(禁じる指定)))
        .map(|(番号, _)| {
            違反::行単位(
                表記.to_path_buf(),
                番号 + 1,
                format!("{禁じる指定}の指定がある。開発中のビルドだけが組むときに渡す指定であり、ワークスペースの設定とプロファイルには書かない(本番のビルドの標準ライブラリがDLLになる)"),
            )
        })
        .collect()
}
