//! アニメーション評価とブレンド(判断43)。アセット層(スキン・クリップの読込)を消費し、
//! GPU境界向けのスキン行列を計算する純粋な評価ロジックだけを持つ。
//!
//! 姿勢・関節・混ぜる割合とその破れと評価の入口で語彙の数が多く、クレートの平坦な再エクスポートへ混ぜると
//! 呼び出し側が出どころを追えなくなるため、モジュールごと公開する。

#[path = "animation/blend.rs"]
mod blend;
#[path = "animation/evaluate.rs"]
mod evaluate;
#[path = "animation/pose.rs"]
mod pose;
#[path = "animation/キーフレームの補間.rs"]
mod キーフレームの補間;
#[path = "animation/ジョイントの姿勢.rs"]
mod ジョイントの姿勢;
#[cfg(test)]
#[path = "animation/スキンtest準備.rs"]
mod スキンtest準備;
#[path = "animation/スキン行列.rs"]
mod スキン行列;
#[cfg(test)]
#[path = "animation/スキン行列tests.rs"]
mod スキン行列tests;
#[path = "animation/チャンネルの評価.rs"]
mod チャンネルの評価;
#[cfg(test)]
#[path = "animation/バインド時姿勢の評価tests.rs"]
mod バインド時姿勢の評価tests;
#[cfg(test)]
#[path = "animation/ブレンドtests.rs"]
mod ブレンドtests;
#[path = "animation/姿勢のブレンド係数def.rs"]
mod 姿勢のブレンド係数def;
#[cfg(test)]
#[path = "animation/姿勢の評価tests.rs"]
mod 姿勢の評価tests;

pub use blend::ブレンドする;
pub use evaluate::姿勢を評価する;
pub use pose::姿勢;
pub use ジョイントの姿勢::関節TRS;
pub use スキン行列::{calcスキン行列, スキン行列List};
pub use 姿勢のブレンド係数def::{姿勢のブレンド係数, 姿勢のブレンド係数の生成Error};
