//! 剛体の接触の一刻みの工程(判断19)。
//! 基本刻みを整数nで細分し、細分1本の中で予測・接触・反復・速度再構成・速度段階・休止判定・刻み境界確定を回す。

#[cfg(test)]
#[path = "pipeline/受理の破れの読み取りdef.rs"]
mod 受理の破れの読み取りdef;
#[cfg(test)]
#[path = "pipeline/受理の破れの数えdef.rs"]
mod 受理の破れの数えdef;
#[path = "pipeline/剛体どうしの行.rs"]
mod 剛体どうしの行;
#[path = "pipeline/pipeline_contact_batch.rs"]
mod pipeline_contact_batch;
#[path = "pipeline/剛体の接触の工程def.rs"]
mod 剛体の接触の工程def;
#[path = "pipeline/接触の工程errordef.rs"]
mod 接触の工程errordef;
#[path = "pipeline/履歴の引き継ぎ.rs"]
mod 履歴の引き継ぎ;
#[path = "pipeline/接触履歴の保持def.rs"]
mod 接触履歴の保持def;
#[path = "pipeline/剛体どうしの位置反復.rs"]
mod 剛体どうしの位置反復;
#[path = "pipeline/静的世界の位置反復.rs"]
mod 静的世界の位置反復;
#[path = "pipeline/接触の解法ソルバーdef.rs"]
mod 接触の解法ソルバーdef;
#[path = "pipeline/接触の空間と世界def.rs"]
mod 接触の空間と世界def;
#[path = "pipeline/静的世界の行.rs"]
mod 静的世界の行;
#[path = "pipeline/物理刻みの工程.rs"]
mod 物理刻みの工程;
#[path = "pipeline/細分の工程.rs"]
mod 細分の工程;
#[path = "pipeline/速度段階の工程.rs"]
mod 速度段階の工程;
#[path = "pipeline/剛体どうしの速度段階.rs"]
mod 剛体どうしの速度段階;
#[path = "pipeline/解法の計器.rs"]
mod 解法の計器;
#[cfg(test)]
#[path = "pipeline/段階a3.rs"]
mod 段階a3;
#[path = "pipeline/刻みの初めに取り出した作用def.rs"]
mod 刻みの初めに取り出した作用def;
#[path = "pipeline/最初の細分の衝撃.rs"]
mod 最初の細分の衝撃;
#[path = "pipeline/細分の配置.rs"]
mod 細分の配置;
#[path = "pipeline/細分の予測.rs"]
mod 細分の予測;
#[path = "pipeline/細分の休止の判定.rs"]
mod 細分の休止の判定;
#[path = "pipeline/仮の乗数.rs"]
mod 仮の乗数;
#[path = "pipeline/接触の品質と時間の構成値def.rs"]
mod 接触の品質と時間の構成値def;

#[cfg(test)]
#[path = "pipeline/接触の試験のパイプラインの場面.rs"]
mod 接触の試験のパイプラインの場面;
#[cfg(test)]
#[path = "pipeline/island_wake_tests.rs"]
mod island_wake_tests;
#[cfg(test)]
#[path = "pipeline/接触の工程test準備.rs"]
mod 接触の工程test準備;
#[cfg(test)]
#[path = "pipeline/接触の工程tests.rs"]
mod 接触の工程tests;
#[cfg(test)]
#[path = "pipeline/基準原点の選択tests.rs"]
mod 基準原点の選択tests;
#[cfg(test)]
#[path = "pipeline/休止の時間の不変性tests.rs"]
mod 休止の時間の不変性tests;
#[cfg(test)]
#[path = "pipeline/side_by_side_fixture.rs"]
mod side_by_side_fixture;
#[cfg(test)]
#[path = "pipeline/side_by_side_rest_record.rs"]
mod side_by_side_rest_record;
#[cfg(test)]
#[path = "pipeline/side_by_side_rest_tests.rs"]
mod side_by_side_rest_tests;
#[cfg(test)]
#[path = "pipeline/stacked_slope_cone_record.rs"]
mod stacked_slope_cone_record;
#[cfg(test)]
#[path = "pipeline/接触の対の乗数の集計def.rs"]
mod 接触の対の乗数の集計def;
#[cfg(test)]
#[path = "pipeline/坂の上の二段の箱test準備.rs"]
mod 坂の上の二段の箱test準備;
#[cfg(test)]
#[path = "pipeline/坂の上の二段の箱の計器.rs"]
mod 坂の上の二段の箱の計器;
#[cfg(test)]
#[path = "pipeline/stacked_slope_record.rs"]
mod stacked_slope_record;
#[cfg(test)]
#[path = "pipeline/坂の上の二段の箱の幾何def.rs"]
mod 坂の上の二段の箱の幾何def;
#[cfg(test)]
#[path = "pipeline/坂の上の二段の箱tests.rs"]
mod 坂の上の二段の箱tests;
#[cfg(test)]
#[path = "pipeline/細分の衝撃tests.rs"]
mod 細分の衝撃tests;
#[cfg(test)]
#[path = "pipeline/tower_eigen_distribution_record.rs"]
mod tower_eigen_distribution_record;
#[cfg(test)]
#[path = "pipeline/tower_fixture.rs"]
mod tower_fixture;
#[cfg(test)]
#[path = "pipeline/tower_gap_record.rs"]
mod tower_gap_record;
#[cfg(test)]
#[path = "pipeline/tower_invariance_tests.rs"]
mod tower_invariance_tests;
#[cfg(test)]
#[path = "pipeline/tower_manifold_size_record.rs"]
mod tower_manifold_size_record;
#[cfg(test)]
#[path = "pipeline/tower_margin_point_record.rs"]
mod tower_margin_point_record;
#[cfg(test)]
#[path = "pipeline/tower_rest_condition_record.rs"]
mod tower_rest_condition_record;
#[cfg(test)]
#[path = "pipeline/tower_rest_probe.rs"]
mod tower_rest_probe;
#[cfg(test)]
#[path = "pipeline/tower_rest_tests.rs"]
mod tower_rest_tests;
#[cfg(test)]
#[path = "pipeline/tower_row_admission_record.rs"]
mod tower_row_admission_record;
#[cfg(test)]
#[path = "pipeline/tower_run_tally.rs"]
mod tower_run_tally;
#[cfg(test)]
#[path = "pipeline/tower_standing_tests.rs"]
mod tower_standing_tests;
#[cfg(test)]
#[path = "pipeline/tower_substep_count_tests.rs"]
mod tower_substep_count_tests;
#[cfg(test)]
#[path = "pipeline/transition_discard_tests.rs"]
mod transition_discard_tests;
#[cfg(test)]
#[path = "pipeline/transition_history_probe.rs"]
mod transition_history_probe;

pub use 剛体の接触の工程def::剛体の接触の一刻みの工程;
pub use 接触の工程errordef::接触の工程Error;
pub use 接触履歴の保持def::接触履歴の保持;
pub use 接触の解法ソルバーdef::接触の解法ソルバー;
pub use 接触の空間と世界def::接触の空間と世界;
pub use 接触の品質と時間の構成値def::接触の品質と時間の構成値;
