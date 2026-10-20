//! 型の定義の探索の曖昧と欠落の仕様は、定義が見つからない型と同名の定義が複数あって一意に決まらない型を、他の型へ推測で結び付けず、黙って通さずに違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「保証範囲」
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「2. 設計オントロジーの規約検査」

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する説明: &'static [&'static [&'static str]],
}

#[test]
fn 定義が見つからない型は黙って通さず違反にする() {
    let 見本一覧 = [
        見本 {
            見本の名前: "定義が見つからない型への実装",
            ソース一覧: vec![("crates/a/src/x.rs", "impl M不変Data for 幻 {}\nimpl MCommand for 幻 {}\n".to_string())],
            期待する説明: &[&["MCommand `幻` の定義(struct/enum)が見つかりません"], &["M不変Data `幻` の定義(struct/enum)が見つかりません"]],
        },
        見本 {
            見本の名前: "同じファイルに定義が無く別のファイルに同名の定義が2つあっても推測で結び付けない",
            ソース一覧: vec![
                ("crates/a/src/x.rs", "pub struct 位置 {\n    pub 東: f32,\n}\n".to_string()),
                ("crates/b/src/y.rs", "pub struct 位置 {\n    pub 北: f32,\n}\n".to_string()),
                ("crates/c/src/z.rs", "impl M不変Data for 位置 {}\n".to_string()),
            ],
            期待する説明: &[&["設計オントロジー: M不変Data `位置` の定義(struct/enum)が見つかりません"]],
        },
    ];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, 見本.期待する説明);
    }
}

#[test]
fn 同名の定義が複数あって一意に決まらない型は黙って通さず違反にする() {
    let 見本一覧 = [見本 {
        見本の名前: "同じファイルに同名の定義が複数ある",
        ソース一覧: vec![(
            "crates/a/src/x.rs",
            "mod a {\n    struct 値;\n}\nmod b {\n    struct 値<'a> {\n        参照: &'a i32,\n    }\n}\nimpl M不変Data for 値<'_> {}\n".to_string(),
        )],
        期待する説明: &[&["M不変Data `値` の同名の定義が複数あり一意に決まらない"]],
    }];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, 見本.期待する説明);
    }
}

#[test]
fn 項目の位置で波括弧を使って呼んだマクロの本体はマクロの呼び出しの中でありマクロの定義と局所のマクロは局所の位置である() {
    違反の説明が期待どおりであることを確かめる(
        "マクロの呼び出しの中の同名の項目を型の定義として採らず、直下の定義だけで一意に決まる",
        vec![(
            "crates/a/src/x.rs",
            "素通し! {\n    pub struct 値 {\n        東: std::cell::Cell<f32>,\n    }\n}\npub struct 値;\nimpl M不変Data for 値 {}\n".to_string(),
        )],
        &[],
    );
}
