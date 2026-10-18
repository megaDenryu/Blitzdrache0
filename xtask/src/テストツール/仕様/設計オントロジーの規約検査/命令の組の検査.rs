//! 命令の組(`MCommandTuple`)の仕様は、`MCommand` を名乗る型だけを並べた構造体であり、`MStateMachineCommandInput` を名乗る型がコマンドか命令の組のちょうど1つであり、必須入力の束と排他であることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.6.1 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const コマンド2つの定義: &str = "#[derive(Clone)]\npub enum 水平移動の操作 {\n    止まる,\n}\nimpl M不変Data for 水平移動の操作 {}\nimpl MStateMachineCommandInput for 水平移動の操作 {}\nimpl MCommand for 水平移動の操作 {}\n#[derive(Clone)]\npub enum ジャンプの操作 {\n    ジャンプする,\n}\nimpl M不変Data for ジャンプの操作 {}\nimpl MStateMachineCommandInput for ジャンプの操作 {}\nimpl MCommand for ジャンプの操作 {}\n";

fn 組を足した違反の説明一覧(組の定義: &str) -> Vec<String> {
    let 内容 = format!("{コマンド2つの定義}{組の定義}impl M不変Data for 胴体の命令 {{}}\nimpl MStateMachineCommandInput for 胴体の命令 {{}}\nimpl MCommandTuple for 胴体の命令 {{}}\n");
    違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)])
}

// 反証: フィールドの型を確かめないと、コマンドでない値を混ぜた組が命令の全体として通り、公理が組を通してその値を変換用の素材にしたと数える。
#[test]
fn コマンドでない型をフィールドに持つ命令の組は違反にする() {
    let 説明一覧 = 組を足した違反の説明一覧("pub struct 倒し量;\n#[derive(Clone)]\npub struct 胴体の命令 {\n    水平移動: 水平移動の操作,\n    倒し量: 倒し量,\n}\n");
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("MCommandTuple `胴体の命令` のフィールド `倒し量` の型 `倒し量` が `MCommand` を名乗っていない"));
}

#[test]
fn 包みに入れたコマンドをフィールドに持つ命令の組は違反にする() {
    let 説明一覧 = 組を足した違反の説明一覧("#[derive(Clone)]\npub struct 胴体の命令 {\n    水平移動: Vec<水平移動の操作>,\n}\n");
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("のフィールド `水平移動` の型の表記 `Vec<水平移動の操作>` を1つの名前として読めない"));
}

#[test]
fn 列挙の命令の組は違反にする() {
    let 説明一覧 = 組を足した違反の説明一覧("#[derive(Clone)]\npub enum 胴体の命令 {\n    動く(水平移動の操作),\n}\n");
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("MCommandTuple `胴体の命令` は struct 定義が必要です"));
}

#[test]
fn コマンドと命令の組を同時に名乗る型は違反にする() {
    let 内容 = format!("{コマンド2つの定義}impl MCommandTuple for ジャンプの操作 {{}}\n");
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)]);
    assert!(説明一覧.iter().any(|説明| 説明.contains("MCommandTuple `ジャンプの操作` は `MCommand` も名乗っている")), "{説明一覧:?}");
}

#[test]
fn コマンドと命令の組のどちらも名乗らない状態遷移が受け取る命令は違反にする() {
    let 内容 = "#[derive(Clone)]\npub enum 合図 {\n    鳴らす,\n}\nimpl M不変Data for 合図 {}\nimpl MStateMachineCommandInput for 合図 {}\n";
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", 内容)]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("MStateMachineCommandInput `合図` は `MCommand` と `MCommandTuple` のどちらも名乗っていない"));
}

// 反証: 命令の組と必須入力の束の排他を検査しないと、コマンドだけを並べた構造体が両方を名乗り、状態遷移のコマンドの位置と状態遷移パラメータの位置のどちらへも入れられる。
#[test]
fn 命令の組と必須入力の束を同時に名乗る型は違反にする() {
    let 説明一覧 = 組を足した違反の説明一覧("#[derive(Clone)]\npub struct 胴体の命令 {\n    水平移動: 水平移動の操作,\n}\nimpl MParameter for 胴体の命令 {}\n");
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("MParameter `胴体の命令` は `MCommandTuple` も名乗っている"), "{説明一覧:?}");
}
