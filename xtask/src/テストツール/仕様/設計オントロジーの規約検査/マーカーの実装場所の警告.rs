//! @contract @see マーカーの実装場所の警告の仕様は、設計解釈マーカーを実装した型の実装が定義と別のファイルにあれば、違反でなく警告にし、型の名前だけで判定する範囲に限ることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「警告にする規則」

use std::path::PathBuf;

use super::設計オントロジーの規約検査test準備::{ソース, 警告の在り処一覧, 警告の説明一覧, 違反の説明一覧};

const 設計解釈マーカーを実装した型の定義: &str = "pub struct 規則;\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n";

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する在り処: Vec<(&'static str, usize)>,
}

fn 警告の在り処を確かめる(見本一覧: Vec<見本>) {
    for 見本 in 見本一覧 {
        let ソース一覧 = 見本.ソース一覧.iter().map(|(パス, 内容)| ソース(パス, 内容)).collect();
        let 期待: Vec<(PathBuf, usize)> = 見本.期待する在り処.iter().map(|(パス, 行番号)| (PathBuf::from(*パス), *行番号)).collect();
        assert_eq!(警告の在り処一覧(ソース一覧), 期待, "{}", 見本.見本の名前);
    }
}

#[test]
fn 設計解釈マーカーを実装した型の実装が定義と別のファイルにあれば実装場所の警告にし同じファイルなら警告しない() {
    警告の在り処を確かめる(vec![
        見本 {
            見本の名前: "定義と同じファイルの実装",
            ソース一覧: vec![(
                "crates/a/src/x.rs",
                format!("{設計解釈マーカーを実装した型の定義}impl 規則 {{\n    pub fn 読む(&self) {{}}\n}}\nimpl Clone for 規則 {{\n    fn clone(&self) -> Self {{\n        Self\n    }}\n}}\n"),
            )],
            期待する在り処: vec![],
        },
        見本 {
            見本の名前: "別のファイルにある固有の実装",
            ソース一覧: vec![
                ("crates/a/src/x.rs", 設計解釈マーカーを実装した型の定義.to_string()),
                ("crates/a/src/y.rs", "use crate::x::規則;\nimpl 規則 {\n    pub fn 変える(&mut self) {}\n}\n".to_string()),
            ],
            期待する在り処: vec![("crates/a/src/y.rs", 2)],
        },
        見本 {
            見本の名前: "別のファイルにあるトレイトの実装と unsafe の実装",
            ソース一覧: vec![
                ("crates/a/src/x.rs", 設計解釈マーカーを実装した型の定義.to_string()),
                ("crates/a/src/y.rs", "impl crate::x::変更 for crate::x::規則 {}\nunsafe impl Send for crate::x::規則 {}\n".to_string()),
            ],
            期待する在り処: vec![("crates/a/src/y.rs", 1), ("crates/a/src/y.rs", 2)],
        },
    ]);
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
fn 別のクレートの同名の型と全称の実装は型の名前だけで判定できないため実装場所の警告の対象にしない() {
    警告の在り処を確かめる(vec![見本 {
        見本の名前: "別のクレートの同名の型と全称の実装",
        ソース一覧: vec![
            ("crates/a/src/x.rs", format!("{設計解釈マーカーを実装した型の定義}pub struct T;\nimpl M不変Data for T {{}}\n")),
            ("crates/b/src/y.rs", "pub struct 規則;\nimpl 規則 {\n    pub fn 変える(&mut self) {}\n}\n".to_string()),
            ("crates/a/src/z.rs", "impl<T: Clone> 変更 for T {}\nimpl<T> 変更 for &mut T {}\n".to_string()),
        ],
        期待する在り処: vec![],
    }]);
}
