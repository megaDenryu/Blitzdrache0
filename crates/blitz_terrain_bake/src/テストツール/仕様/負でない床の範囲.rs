//! @explain @see 負でない床をu16にする関数が、範囲の外と非有限の値に値なしを返すことを検査する仕様の回帰テスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_terrain_bakeのAPI.md`「8. 負でない床を整数にする」

use crate::負でない床をu16にする;

#[test]
fn 負でない床をu16にする関数は範囲の外と非有限の値に値なしを返す() {
    let 見本 = [("負の1", -1.0_f32), ("負の0.5", -0.5), ("上限の65536", 65_536.0), ("NaN", f32::NAN), ("正の無限大", f32::INFINITY), ("負の無限大", f32::NEG_INFINITY)];
    let 失敗一覧: Vec<String> = 見本.into_iter().filter(|(_, 床)| 負でない床をu16にする(*床).is_some()).map(|(名前, 床)| format!("{名前}({床})に値を返した")).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
