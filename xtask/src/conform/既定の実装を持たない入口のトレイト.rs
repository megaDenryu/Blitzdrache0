//! 既定の実装を持たない入口のトレイトの検査。受け取るのはリポジトリの中のソースの読み手、返すのは違反と検査した件数の報告か、ファイルを読めなかった理由である。
//!
//! 読み込み器の包み `DLLの世界実行` は、`世界実行の入口` の全部のメソッドをゲームのDLLの中身へ渡す。トレイトに既定の実装を持つメソッドが足されると、包みがそのメソッドを書かなくてもコンパイルが通り、包みは中身へ渡さずに既定の実装を黙って使う。
//! そのため、表に載せたトレイトの宣言の波括弧の中に、本体の波括弧を持つメソッドがあれば違反にする。`ゲームのDLLの入口` も、読み込み器が `dyn` で呼ぶ契約として同じ決まりに置く。
//! 原文はコメントと文字列を落としたコードだけの行で読む。表のファイルにトレイトの宣言が見つからなければ、表が古くなったとして違反にする。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.3。

use std::path::Path;

use super::error::規約検査Error;
use super::report::検査の報告;
use super::violation::違反;
use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use super::原文の字句解析::コードだけの行一覧;
use super::検査した件数の報告::検査した件数;

/// 既定の実装を持たせないトレイトの、宣言を持つファイルの表記とトレイトの名前。
const 対象のトレイトlist: [(&str, &str); 2] = [
    ("crates/blitz_world_execution/src/世界実行def/世界実行の入口def.rs", "世界実行の入口"),
    ("crates/blitz_world_execution/src/ゲームのdllの入口def.rs", "ゲームのDLLの入口"),
];

pub fn try_全トレイトを検査する(読み手: &リポジトリの中のソースの読み手) -> Result<検査の報告, 規約検査Error> {
    let mut 違反list = Vec::new();
    for (表記, 名前) in 対象のトレイトlist {
        let 内容 = 読み手.try_読む(Path::new(表記))?;
        違反list.extend(find既定の実装(Path::new(表記), 名前, &コードだけの行一覧(&内容)));
    }
    let 件数 = 検査した件数::new("既定の実装を持たないことを確かめた、読み込み器の包みが中身へ渡す入口のトレイト".to_string(), 対象のトレイトlist.len());
    Ok(検査の報告::new(違反list, Vec::new()).検査した件数を足す(件数))
}

// トレイトの宣言の行から波括弧の深さを数え、深さ1(トレイトの本体の直下)で開く波括弧を、既定の実装の本体として行ごとに1件の違反にする。
fn find既定の実装(表記: &Path, 名前: &str, 行一覧: &[String]) -> Vec<違反> {
    let 宣言の頭 = format!("trait {名前}");
    let Some((始まりの行, 始まりの位置)) = 行一覧.iter().enumerate().find_map(|(番号, 行)| find宣言の頭(行, &宣言の頭).map(|位置| (番号, 位置))) else {
        return vec![違反::ファイル単位(
            表記.to_path_buf(),
            format!("トレイト {名前} の宣言が見つからない。宣言を動かしたなら、既定の実装を持たない入口のトレイトの表を直す"),
        )];
    };
    let mut 深さ = 0usize;
    let mut 違反list = Vec::new();
    for (番号, 行) in 行一覧.iter().enumerate().skip(始まりの行) {
        let 見る部分 = if 番号 == 始まりの行 { 行.get(始まりの位置..).unwrap_or_default() } else { 行.as_str() };
        let mut この行に本体があるか = false;
        let mut 閉じたか = false;
        for 文字 in 見る部分.chars() {
            match 文字 {
                '{' => {
                    この行に本体があるか |= 深さ == 1;
                    深さ += 1;
                }
                '}' => {
                    深さ = 深さ.saturating_sub(1);
                    閉じたか = 深さ == 0;
                }
                _ => {}
            }
            if 閉じたか {
                break;
            }
        }
        if この行に本体があるか {
            違反list.push(違反::行単位(
                表記.to_path_buf(),
                番号 + 1,
                format!("トレイト {名前} が既定の実装を持つ。読み込み器の包みが中身へ渡さずに既定の実装を使うため、本体を消して実装の側へ移す"),
            ));
        }
        if 閉じたか {
            break;
        }
    }
    違反list
}

// 宣言の頭の直後が名前の続きの字でないときだけ、その位置を宣言とみなす。`trait 世界実行の入口XYZ` を取り違えないためである。
fn find宣言の頭(行: &str, 宣言の頭: &str) -> Option<usize> {
    let 位置 = 行.find(宣言の頭)?;
    let 直後 = 行.get(位置 + 宣言の頭.len()..)?.chars().next();
    match 直後 {
        Some(文字) if 文字.is_alphanumeric() || 文字 == '_' => None,
        _ => Some(位置),
    }
}
