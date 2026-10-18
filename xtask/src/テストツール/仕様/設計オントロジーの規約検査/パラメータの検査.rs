//! 必須入力の束(`MParameter`)の仕様は、任意の値(`Option<`)を持たず、コマンドだけを並べた構造体が名乗らないことを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「2.6.1 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const コマンド2つの定義: &str = "#[derive(Clone)]\npub enum 経路の命令 {\n    命令が無い,\n}\nimpl M不変Data for 経路の命令 {}\nimpl MStateMachineCommandInput for 経路の命令 {}\nimpl MCommand for 経路の命令 {}\n#[derive(Clone)]\npub enum 旅行者の意図 {\n    静止,\n}\nimpl M不変Data for 旅行者の意図 {}\nimpl MStateMachineCommandInput for 旅行者の意図 {}\nimpl MCommand for 旅行者の意図 {}\n";

#[test]
fn 必須入力の束を実装する型の定義が任意の値のフィールドを持つと違反にする() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "#[derive(Clone)]\npub struct 状態遷移パラメータ {\n    pub 経過時間: 経過時間,\n    pub 乱数の種: Option<u64>,\n}\nimpl M不変Data for 状態遷移パラメータ {}\nimpl MParameter for 状態遷移パラメータ {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("MParameter `状態遷移パラメータ` の定義は `Option<` のフィールドを持てません"));
    assert!(説明一覧[0].contains("任意の指定を束ねるなら `MOptions` を使う"));
}

// 反証: この検査が無いと、2026-09-28 に起きた取り違え(コマンドだけを並べた構造体が MParameter を名乗る)がそのまま通る。
#[test]
fn コマンドだけを並べた構造体が必須入力の束を名乗ると違反にする() {
    let 定義 = "#[derive(Clone)]\npub struct 更新への入力 {\n    開閉の命令: 経路の命令,\n    旅行者の意図: 旅行者の意図,\n}\n";
    let 内容 = format!("{コマンド2つの定義}{定義}impl M不変Data for 更新への入力 {{}}\nimpl MParameter for 更新への入力 {{}}\n");
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("MParameter `更新への入力` のフィールドはどれも `MCommand` を名乗る型である"), "{説明一覧:?}");
}
