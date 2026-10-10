//! コマンドだけを並べた引数オブジェクトの検査の試験。`MParameter` を名乗る構造体のフィールドがどれも `MCommand` なら違反になり、
//! コマンドでない値を1つでも含むなら違反にならないことと、`MCommandTuple` も名乗る型を排他の検査と重ねて報告しないことを固定する。

use super::設計オントロジーの規約検査tests::{ソース, 全部の説明関数を連ねた違反の説明一覧};

const コマンド2つの定義: &str = "#[derive(Clone)]\npub enum 経路の命令 {\n    命令が無い,\n}\nimpl M不変Data for 経路の命令 {}\nimpl MStateMachineCommandInput for 経路の命令 {}\nimpl MCommand for 経路の命令 {}\n#[derive(Clone)]\npub enum 旅行者の意図 {\n    静止,\n}\nimpl M不変Data for 旅行者の意図 {}\nimpl MStateMachineCommandInput for 旅行者の意図 {}\nimpl MCommand for 旅行者の意図 {}\n";

fn 引数オブジェクトを足した違反の説明一覧(定義: &str, 追加の実装: &str) -> Vec<String> {
    let 内容 = format!("{コマンド2つの定義}{定義}impl M不変Data for 更新への入力 {{}}\nimpl MParameter for 更新への入力 {{}}\n{追加の実装}");
    全部の説明関数を連ねた違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)])
}

// 反証: この検査が無いと、2026-09-28 に起きた取り違え(コマンドだけを並べた構造体が MParameter を名乗る)がそのまま通る。
#[test]
fn 構文解析_コマンドだけを並べた構造体が必須入力の束を名乗ると違反になる() {
    let 説明一覧 = 引数オブジェクトを足した違反の説明一覧("#[derive(Clone)]\npub struct 更新への入力 {\n    開閉の命令: 経路の命令,\n    旅行者の意図: 旅行者の意図,\n}\n", "");
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("MParameter `更新への入力` のフィールドはどれも `MCommand` を名乗る型である"), "{説明一覧:?}");
}

#[test]
fn 構文解析_コマンドでない値を含む必須入力の束は違反にならない() {
    let 説明一覧 = 引数オブジェクトを足した違反の説明一覧("pub struct 経過時間;\n#[derive(Clone)]\npub struct 更新への入力 {\n    開閉の命令: 経路の命令,\n    経過時間: 経過時間,\n}\n", "");
    assert!(説明一覧.is_empty(), "{説明一覧:?}");
}

#[test]
fn 構文解析_命令の組も名乗る型は排他の検査だけが報告する() {
    let 追加の実装 = "impl MStateMachineCommandInput for 更新への入力 {}\nimpl MCommandTuple for 更新への入力 {}\n";
    let 説明一覧 = 引数オブジェクトを足した違反の説明一覧("#[derive(Clone)]\npub struct 更新への入力 {\n    開閉の命令: 経路の命令,\n}\n", 追加の実装);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("は `MCommandTuple` も名乗っている"), "{説明一覧:?}");
}
