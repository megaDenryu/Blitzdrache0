//! @contract @see コマンドと読むだけの入力の型の仕様は、`MCommand` を名乗る型が列挙であり、`MStateMachineReadOnlyInput` を名乗る型が構造体であることを、日本語のディレクトリの下に置いた型にも課すことを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

struct 見本 {
    見本の名前: &'static str,
    ソース一覧: Vec<(&'static str, String)>,
    期待する説明: &'static [&'static [&'static str]],
}

fn 見本を確かめる(見本一覧: Vec<見本>) {
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, 見本.ソース一覧, 見本.期待する説明);
    }
}

#[test]
fn コマンドを名乗る型が列挙でなければ違反にし日本語のディレクトリの下の型にも課す() {
    見本を確かめる(vec![
        見本 {
            見本の名前: "コマンドが構造体",
            ソース一覧: vec![("crates/a/src/x.rs", "pub struct 意図;\nimpl M不変Data for 意図 {}\nimpl MCommand for 意図 {}\n".to_string())],
            期待する説明: &[&["MCommand `意図` は enum 定義が必要です"]],
        },
        見本 {
            見本の名前: "日本語のディレクトリの下に置いたコマンドが構造体",
            ソース一覧: vec![
                ("crates/a/src/接触.rs", "#[path = \"接触/シーン.rs\"]\nmod シーン;\n".to_string()),
                ("crates/a/src/接触/シーン.rs", "pub struct 衝突の指示;\nimpl MCommand for 衝突の指示 {}\n".to_string()),
            ],
            期待する説明: &[&["MCommand `衝突の指示` は enum 定義が必要です"]],
        },
    ]);
}

#[test]
fn 読むだけの入力を名乗る型が構造体でなければ違反にし日本語のディレクトリの下の型にも課す() {
    見本を確かめる(vec![
        見本 {
            見本の名前: "読むだけの入力が列挙",
            ソース一覧: vec![("crates/a/src/x.rs", "pub enum 規則 {\n    甲,\n}\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n".to_string())],
            期待する説明: &[&["MStateMachineReadOnlyInput `規則` は struct 定義が必要です"]],
        },
        見本 {
            見本の名前: "日本語のディレクトリの下に置いた読むだけの入力が列挙",
            ソース一覧: vec![
                ("crates/a/src/接触.rs", "#[path = \"接触/シーン.rs\"]\nmod シーン;\n".to_string()),
                (
                    "crates/a/src/接触/シーン.rs",
                    "pub enum 衝突の規則 {\n    甲,\n}\nimpl M不変Data for 衝突の規則 {}\nimpl MStateMachineReadOnlyInput for 衝突の規則 {}\n".to_string(),
                ),
            ],
            期待する説明: &[&["MStateMachineReadOnlyInput `衝突の規則` は struct 定義が必要です"]],
        },
    ]);
}
