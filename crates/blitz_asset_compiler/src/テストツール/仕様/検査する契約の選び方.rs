//! 検査する契約を引数の並びから選ぶ約束の仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「glTF の入力契約の検査と読み取り」

use crate::検査する契約;

#[test]
fn 部品と群の原型の両方を指定したときは部品を採る() {
    let 引数一覧 = vec!["--archetype".to_string(), "--part".to_string(), "部品.glb".to_string()];
    let (読んだ, 残り) = 検査する契約::引数一覧から取り出す(&引数一覧);
    assert_eq!(読んだ, 検査する契約::部品);
    assert_eq!(残り, vec!["部品.glb".to_string()]);
}

#[test]
fn 契約の指定が無ければ静的シーンの契約で検査する() {
    let (読んだ, _) = 検査する契約::引数一覧から取り出す(&["小物.glb".to_string()]);
    assert_eq!(読んだ, 検査する契約::静的シーン);
}
