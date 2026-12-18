//! @contract @see 命令の組(`MCommandTuple`)の仕様は、`MCommand` を名乗る型だけを並べた構造体であり、`MStateMachineCommandInput` を名乗る型がコマンドか命令の組のどちらかを名乗ることを守る。同時に名乗ることの違反は排他の分類の検査が守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.6.1 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{組を足した内容, 違反の説明が期待どおりであることを確かめる};

struct 見本 {
    見本の名前: &'static str,
    組の定義: &'static str,
    期待する説明: &'static str,
}

// @rejected @purpose 反証: フィールドの型を確かめないと、コマンドでない値を混ぜた組が命令の全体として通り、公理が組を通してその値を変換用の素材にしたと数える。
#[test]
fn 命令の組はコマンドを名乗る型だけを並べた構造体でなければ違反にする() {
    let 見本一覧 = [
        見本 {
            見本の名前: "コマンドでない型をフィールドに持つ",
            組の定義: "pub struct 倒し量;\n#[derive(Clone)]\npub struct 胴体の命令 {\n    水平移動: 水平移動の操作,\n    倒し量: 倒し量,\n}\n",
            期待する説明: "MCommandTuple `胴体の命令` のフィールド `倒し量` の型 `倒し量` が `MCommand` を名乗っていない",
        },
        見本 {
            見本の名前: "包みに入れたコマンドをフィールドに持つ",
            組の定義: "#[derive(Clone)]\npub struct 胴体の命令 {\n    水平移動: Vec<水平移動の操作>,\n}\n",
            期待する説明: "のフィールド `水平移動` の型の表記 `Vec<水平移動の操作>` を1つの名前として読めない",
        },
        見本 {
            見本の名前: "列挙である",
            組の定義: "#[derive(Clone)]\npub enum 胴体の命令 {\n    動く(水平移動の操作),\n}\n",
            期待する説明: "MCommandTuple `胴体の命令` は struct 定義が必要です",
        },
    ];
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, vec![("crates/a/src/x.rs", 組を足した内容(見本.組の定義))], &[&[見本.期待する説明]]);
    }
}

#[test]
fn 状態遷移が受け取る命令を名乗る型はコマンドか命令の組のどちらも名乗らなければ違反にする() {
    違反の説明が期待どおりであることを確かめる(
        "コマンドと命令の組のどちらも名乗らない",
        vec![(
            "crates/a/src/x.rs",
            "#[derive(Clone)]\npub enum 合図 {\n    鳴らす,\n}\nimpl M不変Data for 合図 {}\nimpl MStateMachineCommandInput for 合図 {}\n".to_string(),
        )],
        &[&["MStateMachineCommandInput `合図` は `MCommand` と `MCommandTuple` のどちらも名乗っていない"]],
    );
}
