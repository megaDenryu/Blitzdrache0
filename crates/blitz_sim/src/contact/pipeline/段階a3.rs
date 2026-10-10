//! Issue #103の段階A3と段階A4が、剛体どうしの接触(箱10段の塔と坂の上の2段の箱)について読む計器。
//! 段階A5の5つ(`increment_uncertainty`・`tower_discard_count`・`alternative_discard_tower`・`counterfactual_discard`・`tower_rest_quality`)も同じ場面を読むため、この木に置く。
//! 9つの計器が共有する「場面を組んで刻みを進める」段取りは`body_scene_run`が持つ。各計器は集計の中身だけを持つ。
//! 坂(剛体と静的世界の接触)の側は `crates/blitz_sim/src/contact/scene/numeric_contract_record/許容差依存/固有の向きの切り替え/` が持つ。
//! 剛体どうしを別に測るのは、この連立方程式が2つの動く剛体の自由度12を持ち、階数不足の向きの本数も、両側の錨が動く
//! ことによる接線変位の雑音の由来も、坂と違うためである。どれも合否は判定せず、本番の判定と閾値と既定を変えない。
//! 参照: `_doc/計測/剛体の接触の静止摩擦の許容差依存の診断_2026-09-09.md`

#![cfg(test)]

#[path = "段階a3/alternative_discard_tower.rs"]
mod alternative_discard_tower;
#[path = "段階a3/tower_discard_count.rs"]
mod tower_discard_count;
#[path = "段階a3/tower_rest_quality.rs"]
mod tower_rest_quality;
#[path = "段階a3/tower_rest_step.rs"]
mod tower_rest_step;
#[path = "段階a3/休止の質の読み取り.rs"]
mod 休止の質の読み取り;
#[path = "段階a3/判定ごとの捨てた本数の数えdef.rs"]
mod 判定ごとの捨てた本数の数えdef;
#[path = "段階a3/剛体どうしの場面の走行def.rs"]
mod 剛体どうしの場面の走行def;
#[path = "段階a3/反事実の向き.rs"]
mod 反事実の向き;
#[path = "段階a3/反事実の破棄.rs"]
mod 反事実の破棄;
#[path = "段階a3/固有値の相対の広がり.rs"]
mod 固有値の相対の広がり;
#[path = "段階a3/増分の不確かさ.rs"]
mod 増分の不確かさ;
#[path = "段階a3/接線の雑音の床.rs"]
mod 接線の雑音の床;
#[path = "段階a3/由来ごとの行の許容差.rs"]
mod 由来ごとの行の許容差;
