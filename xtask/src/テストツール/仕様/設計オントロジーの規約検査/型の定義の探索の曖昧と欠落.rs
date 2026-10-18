//! 型の定義の探索の曖昧と欠落の仕様は、定義が見つからないときと同名の定義が複数あるときに、他の型へ推測で結び付けず、黙って通さずに違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「保証範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧, 違反の説明が期待どおりであることを確かめる};

struct 見本 {
    見本の名前: &'static str,
    内容: &'static str,
    期待する説明: &'static [&'static [&'static str]],
}

#[test]
fn 定義が見つからない型と同名の定義が複数あって一意に決まらない型は黙って通さず違反にする() {
    let 見本一覧 = [
        見本 {
            見本の名前: "同じファイルに同名の定義が複数ある",
            内容: "mod a {\n    struct 値;\n}\nmod b {\n    struct 値<'a> {\n        参照: &'a i32,\n    }\n}\nimpl M不変Data for 値<'_> {}\n",
            期待する説明: &[&["M不変Data `値` の同名の定義が複数あり一意に決まらない"]],
        },
        見本 {
            見本の名前: "定義が見つからない型への実装",
            内容: "impl M不変Data for 幻 {}\nimpl MCommand for 幻 {}\n",
            期待する説明: &[&["MCommand `幻` の定義(struct/enum)が見つかりません"], &["M不変Data `幻` の定義(struct/enum)が見つかりません"]],
        },
    ];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, vec![("crates/a/src/x.rs", 見本.内容.to_string())], 見本.期待する説明);
    }
}

#[test]
fn 同じファイルに定義が無く別のファイルに同名の定義が2つあっても推測で結び付けず定義が見つからない違反にする() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 位置 {\n    pub 東: f32,\n}\n");
    let 乙 = ソース("crates/b/src/y.rs", "pub struct 位置 {\n    pub 北: f32,\n}\n");
    let 丙 = ソース("crates/c/src/z.rs", "impl M不変Data for 位置 {}\n");
    let 期待 = "設計オントロジー: M不変Data `位置` の定義(struct/enum)が見つかりません".to_string();
    assert_eq!(違反の説明一覧(vec![甲, 乙, 丙]), vec![期待]);
}
