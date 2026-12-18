//! @contract @see 回帰テストフォルダーの外にあるテストの関数を、足場テストの残りとして数える仕様。
//! 参照: `_doc/設計/テストの規則と検査の実装の設計.md`「1. 持ち主」

use std::path::Path;

use crate::conform::足場テストの検査::{find回帰テストディレクトリ外のテスト, 回帰テストディレクトリ外のテストの位置一覧};

const テストを持つ見本: &str = "fn 本体() {}\n\n#[test]\nfn 確かめる() {}\n\n#[tokio::test]\nasync fn 非同期で確かめる() {}\n";
const テストの記述だけを持つ見本: &str = "// #[test] はコメントの中にある\nconst 文面: &str = \"#[test]\";\nfn 本体() {}\n";

#[test]
fn テストの属性と非同期テストの属性の付いた関数を回帰テストフォルダー外の残りとして1件ずつ数える() {
    let 位置一覧 = 回帰テストディレクトリ外のテストの位置一覧::from位置(find回帰テストディレクトリ外のテスト(Path::new("crates/blitz_sim/src/接触足場tests.rs"), テストを持つ見本));
    assert_eq!(位置一覧.足場テストの違反一覧().iter().map(|違反| 違反.行番号).collect::<Vec<_>>(), vec![Some(3), Some(6)]);
}

#[test]
fn ファイル名の末尾が足場testsのファイルの分は消し忘れとして分ける() {
    let 通常 = find回帰テストディレクトリ外のテスト(Path::new("crates/blitz_sim/src/接触.rs"), テストを持つ見本);
    assert!(通常.iter().all(|位置| !位置.足場テストの消し忘れか()));
    let 足場 = find回帰テストディレクトリ外のテスト(Path::new("crates/blitz_sim/src/接触足場tests.rs"), テストを持つ見本);
    assert!(足場.len() == 2 && 足場.iter().all(|位置| 位置.足場テストの消し忘れか()));
}

#[test]
fn 回帰テストフォルダーの下のテストは数えずそれ以外のテストツールの下は数える() {
    for パス in ["crates/blitz_sim/src/テストツール/法則/円の交差.rs", "crates/blitz_sim/src/テストツール.rs"] {
        assert!(find回帰テストディレクトリ外のテスト(Path::new(パス), テストを持つ見本).is_empty(), "{パス}");
    }
    assert_eq!(find回帰テストディレクトリ外のテスト(Path::new("crates/blitz_sim/src/接触/テストツール/x.rs"), テストを持つ見本).len(), 2);
}

#[test]
fn コメントと文字列リテラルの中のテストの属性は数えない() {
    assert!(find回帰テストディレクトリ外のテスト(Path::new("crates/blitz_sim/src/接触.rs"), テストの記述だけを持つ見本).is_empty());
}
