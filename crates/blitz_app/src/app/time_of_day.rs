//! 時間帯の配線。担当するのは「世界の空の宣言を決め、ゲーム時計の世界時刻から、そのフレームの空入力・ライティング入力・
//! 露出倍率を作る」ことである。
//!
//! 空を持つ世界だけが時刻を読む。空を持たない世界はこの配線を1度も通らず、絵は世界が決めた固定の光のままである。
//! 時刻と大気の継続状態と焼き上げの判定は`blitz_appearance`が持ち、ここはそれを起動引数と組んで天空配線へ束ねる。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「段階導入」

mod exposure_elapsed;
#[cfg(test)]
mod indirect_lighting_chain_tests;
pub(in crate::app) mod scene_policy;
#[cfg(test)]
mod scene_policy_tests;
mod step_scan;
mod wiring;
#[path = "time_of_day/描画ごとの見え方の手順.rs"]
mod 描画ごとの見え方の手順;

pub(in crate::app) use step_scan::撮影の有無;
pub(crate) use step_scan::段差走査の指定;
pub(in crate::app) use wiring::フレームの見え方の描画入力;
pub(crate) use wiring::天空の終了時の観測;
pub(in crate::app) use wiring::{天空配線, 生成材料};
pub(in crate::app) use 描画ごとの見え方の手順::{時計と露出を進めた描画, 視点と焼き上げ入力を揃えた描画};
