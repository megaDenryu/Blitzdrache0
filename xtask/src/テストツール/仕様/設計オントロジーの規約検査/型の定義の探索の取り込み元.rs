//! 型の定義の探索の取り込み元の仕様は、実装の位置に定義が無いとき `use` 行と再公開をたどって取り込み元の定義を採り、同名の別の型へ推測で結び付けないことを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「保証範囲」、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧, 違反の説明が期待どおりであることを確かめる};

const 内部可変性を持つ定義: &str = "pub struct 位置 {\n    東: std::cell::Cell<f32>,\n}\n";

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する説明: &'static str,
}

#[test]
fn 実装の位置に定義が無いときは取り込み元の定義を採る() {
    let 見本一覧 = [
        見本 {
            見本の名前: "use の波括弧の群と super の修飾で取り込み同名の別クレートの型には結び付けない",
            ソース一覧: vec![
                ("crates/a/src/x.rs", "pub struct 規則 {\n    速さ: std::cell::Cell<f32>,\n}\n".to_string()),
                ("crates/b/src/x.rs", "pub struct 規則;\n".to_string()),
                ("crates/a/src/z/w.rs", "use super::super::x::{他, 規則};\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n".to_string()),
            ],
            期待する説明: "M不変Data `規則` の定義は内部可変性 `Cell` を持てません",
        },
        見本 {
            見本の名前: "再公開した親のモジュールから取り込む",
            ソース一覧: vec![
                ("crates/a/src/lib.rs", "mod 内;\npub use 内::位置;\n".to_string()),
                ("crates/a/src/内.rs", 内部可変性を持つ定義.to_string()),
                ("crates/a/src/使う.rs", "use crate::位置;\nimpl M不変Data for 位置 {}\n".to_string()),
            ],
            期待する説明: "M不変Data `位置` の定義は内部可変性 `Cell` を持てません",
        },
        見本 {
            見本の名前: "起点の予約語の無い取り込みを子のモジュールからの相対として読む",
            ソース一覧: vec![
                ("crates/a/src/lib.rs", "mod 内;\nuse 内::位置;\nimpl M不変Data for 位置 {}\n".to_string()),
                ("crates/a/src/内.rs", 内部可変性を持つ定義.to_string()),
            ],
            期待する説明: "M不変Data `位置` の定義は内部可変性 `Cell` を持てません",
        },
        見本 {
            見本の名前: "子のモジュールとして無い最初の区切りを外部クレートの型として読む",
            ソース一覧: vec![
                ("crates/a/src/lib.rs", "use 他::位置;\nimpl M不変Data for 位置 {}\n".to_string()),
                ("crates/他/src/lib.rs", 内部可変性を持つ定義.to_string()),
            ],
            期待する説明: "M不変Data `位置` の定義は内部可変性 `Cell` を持てません",
        },
    ];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, &[&[見本.期待する説明]]);
    }
}

#[test]
fn 同じクレートの別モジュールに同名の型があっても別の型として扱い片方の違反を他方へ及ぼさない() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 規則;\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n");
    let 乙 = ソース("crates/a/src/y.rs", "pub struct 規則 {\n    速さ: std::cell::Cell<f32>,\n}\n");
    assert!(違反の説明一覧(vec![甲, 乙]).is_empty());
}

#[test]
fn useのasの別名で取り込んだ型への実装は取り込み元を求められない違反になる() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 規則;\n");
    let 乙 = ソース("crates/a/src/y.rs", "use crate::x::規則 as 法則;\nimpl M不変Data for 法則 {}\nimpl MStateMachineReadOnlyInput for 法則 {}\n");
    let 説明一覧 = 違反の説明一覧(vec![甲, 乙]);
    assert!(!説明一覧.is_empty());
    assert!(説明一覧.iter().all(|説明| 説明.contains("`法則` の use の別名(as)からは取り込み元を求められない(別名を付けずに取り込む)")));
}
