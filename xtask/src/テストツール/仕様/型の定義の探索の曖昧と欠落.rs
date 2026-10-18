//! 型の定義の探索の曖昧と欠落の仕様は、定義が見つからないときと同名の定義が複数あるときに、他の型へ推測で結び付けず、黙って通さずに違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「保証範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

#[test]
fn 同じファイルに定義が無く別のファイルに同名の定義が2つあっても推測で結び付けず定義が見つからない違反にする() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 位置 {\n    pub 東: f32,\n}\n");
    let 乙 = ソース("crates/b/src/y.rs", "pub struct 位置 {\n    pub 北: f32,\n}\n");
    let 丙 = ソース("crates/c/src/z.rs", "impl M不変Data for 位置 {}\n");
    let 期待 = "設計オントロジー: M不変Data `位置` の定義(struct/enum)が見つかりません".to_string();
    assert_eq!(違反の説明一覧(vec![甲, 乙, 丙]), vec![期待]);
}

#[test]
fn 同じファイルに同名の定義が複数あれば黙って通さず一意に決まらない違反にする() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "mod a {\n    struct 値;\n}\nmod b {\n    struct 値<'a> {\n        参照: &'a i32,\n    }\n}\nimpl M不変Data for 値<'_> {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("M不変Data `値` の同名の定義が複数あり一意に決まらない"));
}

#[test]
fn 定義が見つからない型への設計解釈マーカーの実装は定義が見つからない違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "impl M不変Data for 幻 {}\nimpl MCommand for 幻 {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("MCommand `幻` の定義(struct/enum)が見つかりません"));
    assert!(説明一覧[1].contains("M不変Data `幻` の定義(struct/enum)が見つかりません"));
}
