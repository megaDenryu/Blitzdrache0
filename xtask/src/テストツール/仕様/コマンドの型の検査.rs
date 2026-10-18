//! コマンドと読むだけの入力の型の仕様は、`MCommand` を名乗る型が列挙であり、`MStateMachineReadOnlyInput` を名乗る型が構造体であることを、日本語のディレクトリの下に置いた型にも課すことを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

#[test]
fn コマンドを名乗る型が列挙でなく読むだけの入力を名乗る型が構造体でないと違反にする() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub struct 意図;\nimpl M不変Data for 意図 {}\nimpl MCommand for 意図 {}\npub enum 規則 {\n    甲,\n}\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("MCommand `意図` は enum 定義が必要です"));
    assert!(説明一覧[1].contains("MStateMachineReadOnlyInput `規則` は struct 定義が必要です"));
}

#[test]
fn 日本語のディレクトリの下に置いた型にもコマンドは列挙であるという規約を当てる() {
    let 上 = ソース("crates/a/src/接触.rs", "#[path = \"接触/シーン.rs\"]\nmod シーン;\n");
    let 下 = ソース("crates/a/src/接触/シーン.rs", "pub struct 衝突の指示;\nimpl MCommand for 衝突の指示 {}\n");
    let 説明一覧 = 違反の説明一覧(vec![上, 下]);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("MCommand `衝突の指示` は enum 定義が必要です"));
}
