//! 時間帯の配線。担当するのは「世界の空の宣言を決め、ゲーム時計の世界時刻から、そのフレームの空入力・ライティング入力・
//! 露出倍率を作る」ことである。
//!
//! 空を持つ世界だけが時刻を読む。空を持たない世界はこの配線を1度も通らず、絵は世界が決めた固定の光のままである。
//! 時刻と大気の継続状態と焼き上げの判定は`blitz_appearance`が持ち、ここはそれを起動引数と組んで天空配線へ束ねる。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「段階導入」

mod exposure_elapsed;
#[cfg(test)]
mod indirect_lighting_chain_tests;
mod step_scan;
mod wiring;
#[cfg(test)]
#[path = "time_of_day/ゲームとエディターの描画入力の一致の試験.rs"]
mod ゲームとエディターの描画入力の一致の試験;
#[path = "time_of_day/見え方の方式の組の決定.rs"]
pub(in crate::app) mod 見え方の方式の組の決定;
#[cfg(test)]
#[path = "time_of_day/見え方の方式の組の決定の試験.rs"]
mod 見え方の方式の組の決定の試験;
#[cfg(test)]
#[path = "time_of_day/試験の起動設定の作成.rs"]
mod 試験の起動設定の作成;

pub(in crate::app) use exposure_elapsed::自動露出の経過秒の作り方を選ぶ;
pub(in crate::app) use step_scan::撮影の有無;
pub(crate) use step_scan::段差走査の指定;
pub(crate) use wiring::天空の終了時の観測;
pub(in crate::app) use wiring::天空配線;
