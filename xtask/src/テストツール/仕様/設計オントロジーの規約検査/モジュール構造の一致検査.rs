//! モジュール構造の一致検査の仕様は、`mod` の宣言が指す物理のモジュール構造が宣言された論理のモジュール構造と同じであることを守り、別名付けと置き場の食い違いと読めない `#[path]` を違反にする。
//! 参照: CLAUDE.md「モジュール名・ファイル名・ディレクトリ名の日本語化」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

fn 説明一覧(宣言元: &str, 原文: &str) -> Vec<String> {
    違反の説明一覧(vec![ソース(宣言元, 原文)])
}

#[test]
fn モジュール名が物理のファイル名と違う宣言を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/lib.rs", "#[path = \"接触.rs\"]\nmod 衝突;\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("論理は `a::衝突`、物理は `a::接触`"));
    assert!(説明一覧[0].contains("正規形の #[path] は \"衝突.rs\""));
}

#[test]
fn 前置きが宣言元の置き場と違う宣言を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/x.rs", "#[path = \"y/接触.rs\"]\nmod 接触;\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("論理は `a::x::接触`、物理は `a::y::接触`"));
    assert!(説明一覧[0].contains("正規形の #[path] は \"x/接触.rs\""));
}

#[test]
fn modの宣言が続かないpath属性を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/lib.rs", "#[path = \"接触.rs\"]\npub struct 位置;\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("#[path] の属性に mod の宣言が続きません"));
}

#[test]
fn 波括弧付きのmodに付いたpath属性を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/lib.rs", "#[path = \"接触.rs\"]\nmod 接触 {\n    pub struct 位置;\n}\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("波括弧付き"));
}

#[test]
fn 表記を読めないpath属性を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/lib.rs", "#[path =]\nmod 接触;\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("属性の行に文字列がありません"));
}

#[test]
fn 波括弧の内側に書いた別のファイルを指す宣言を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/x.rs", "mod 外 {\n    mod 子;\n}\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("波括弧の内側に置かれたまま別のファイルを指しています"));
}

#[test]
fn 関数の本体の内側に書いた別のファイルを指す宣言を違反にする() {
    let 説明一覧 = 説明一覧("crates/a/src/x.rs", "fn 組み立てる() {\n    mod 子;\n}\n");
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("波括弧の内側に置かれたまま別のファイルを指しています"));
}
