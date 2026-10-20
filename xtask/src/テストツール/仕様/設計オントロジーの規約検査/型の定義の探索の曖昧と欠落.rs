//! 型の定義の探索の曖昧と欠落の仕様は、定義が見つからない型と同名の定義が複数あって一意に決まらない型を、他の型へ推測で結び付けず、黙って通さずに違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「保証範囲」
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「2. 設計オントロジーの規約検査」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明が期待どおりであることを確かめる, 違反の説明一覧};

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する説明: &'static [&'static [&'static str]],
}

struct 一意に決まるかの見本 {
    名前: &'static str,
    内容: &'static str,
    期待する違反: Option<&'static str>,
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

/// 実装の位置のモジュールのマクロの呼び出しの中に同名の定義があれば、型の定義は一意に決まらない。
/// 局所の位置(マクロの定義の本体と、関数の本体の中の局所のマクロの本体)に同名の定義があっても、直下の定義で一意に決まる。
/// 見本は表に並べ、食い違った見本を集めて最後に1回 `assert!` する。
#[test]
fn 実装のモジュールのマクロの呼び出しの中に同名の定義があれば型の定義は一意に決まらない() {
    let 見本一覧 = [
        一意に決まるかの見本 {
            名前: "マクロの呼び出しの中に同名の定義があり、直下にも定義がある",
            内容: "素通し! {\n    pub struct 値 {\n        東: std::cell::Cell<f32>,\n    }\n}\npub struct 値;\nimpl M不変Data for 値 {}\n",
            期待する違反: Some("一意に決まらない"),
        },
        一意に決まるかの見本 {
            名前: "マクロの呼び出しの中に同名の定義が無く、直下に1つだけある",
            内容: "素通し! {\n    pub struct 別;\n}\npub struct 値;\nimpl M不変Data for 値 {}\n",
            期待する違反: None,
        },
        一意に決まるかの見本 {
            名前: "マクロの定義の本体に同名の定義があっても、直下の定義で一意に決まる",
            内容: "macro_rules! 作る {\n    () => {\n        pub struct 値;\n    };\n}\npub struct 値;\nimpl M不変Data for 値 {}\n",
            期待する違反: None,
        },
        一意に決まるかの見本 {
            名前: "関数の本体の中の局所のマクロの本体に同名の定義があっても、直下の定義で一意に決まる",
            内容: "fn 作る() {\n    macro_rules! 作る本体 {\n        () => {\n            pub struct 値;\n        };\n    }\n}\npub struct 値;\nimpl M不変Data for 値 {}\n",
            期待する違反: None,
        },
    ];
    let mut 食い違い一覧 = Vec::new();
    for 見本 in 見本一覧 {
        let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", 見本.内容)]);
        let 期待どおりか = match 見本.期待する違反 {
            Some(一部) => 説明一覧.len() == 1 && 説明一覧[0].contains(一部),
            None => 説明一覧.is_empty(),
        };
        if !期待どおりか {
            食い違い一覧.push(format!("{}: 違反の説明は {:?}", 見本.名前, 説明一覧));
        }
    }
    assert!(食い違い一覧.is_empty(), "{食い違い一覧:?}");
}
