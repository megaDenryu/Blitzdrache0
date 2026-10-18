//! マーカーの実装の置き場の警告の仕様は、設計解釈マーカーを実装した型の実装が定義と別のファイルにあれば、違反でなく警告にし、型の名前だけで判定する範囲に限ることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「警告にする規則」

use std::path::PathBuf;

use super::設計オントロジーの規約検査test準備::{ソース, 警告の在り処一覧, 警告の説明一覧, 違反の説明一覧};

const 設計解釈マーカーを実装した型の定義: &str = "pub struct 規則;\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n";

#[test]
fn 定義と同じファイルの実装は警告にしない() {
    let 本文 = format!("{設計解釈マーカーを実装した型の定義}impl 規則 {{\n    pub fn 読む(&self) {{}}\n}}\nimpl Clone for 規則 {{\n    fn clone(&self) -> Self {{\n        Self\n    }}\n}}\n");
    assert!(警告の在り処一覧(vec![ソース("crates/a/src/x.rs", &本文)]).is_empty());
}

#[test]
fn 別のファイルにある固有の実装はそのファイルと行を名指して警告する() {
    let 甲 = ソース("crates/a/src/x.rs", 設計解釈マーカーを実装した型の定義);
    let 乙 = ソース("crates/a/src/y.rs", "use crate::x::規則;\nimpl 規則 {\n    pub fn 変える(&mut self) {}\n}\n");
    assert_eq!(警告の在り処一覧(vec![甲, 乙]), vec![(PathBuf::from("crates/a/src/y.rs"), 2)]);
}

#[test]
fn 別のファイルにあるトレイトの実装とunsafeの実装は警告する() {
    let 甲 = ソース("crates/a/src/x.rs", 設計解釈マーカーを実装した型の定義);
    let 乙 = ソース("crates/a/src/y.rs", "impl crate::x::変更 for crate::x::規則 {}\nunsafe impl Send for crate::x::規則 {}\n");
    assert_eq!(警告の在り処一覧(vec![甲, 乙]), vec![(PathBuf::from("crates/a/src/y.rs"), 1), (PathBuf::from("crates/a/src/y.rs"), 2)]);
}

#[test]
fn 別のファイルにある設計解釈マーカーの実装は型が付けたマーカーを名指す警告になり違反の一覧には入らない() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 規則;\nimpl M不変Data for 規則 {}\n");
    let 乙 = ソース("crates/a/src/y.rs", "use crate::x::規則;\nimpl MStateMachineReadOnlyInput for 規則 {}\n");
    let 説明一覧 = 警告の説明一覧(vec![甲.clone(), 乙.clone()]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(
        説明一覧[0].starts_with("型 `規則` には設計解釈マーカー(`M不変Data`・`MStateMachineReadOnlyInput`)が付いていますが、この `impl` は定義のファイル(crates/a/src/x.rs)とは別のファイルにあります。"),
        "{説明一覧:?}"
    );
    assert!(説明一覧[0].contains("この `impl` を crates/a/src/x.rs へ移してください。") && 説明一覧[0].contains("この警告は無視してください。"), "{説明一覧:?}");
    assert!(違反の説明一覧(vec![甲, 乙]).is_empty());
}

#[test]
fn 別のクレートの同じ名前の型と全称の実装は警告の対象にしない() {
    let 甲 = ソース("crates/a/src/x.rs", &format!("{設計解釈マーカーを実装した型の定義}pub struct T;\nimpl M不変Data for T {{}}\n"));
    let 乙 = ソース("crates/b/src/y.rs", "pub struct 規則;\nimpl 規則 {\n    pub fn 変える(&mut self) {}\n}\n");
    let 丙 = ソース("crates/a/src/z.rs", "impl<T: Clone> 変更 for T {}\nimpl<T> 変更 for &mut T {}\n");
    assert!(警告の在り処一覧(vec![甲, 乙, 丙]).is_empty());
}
