//! 剛体の接触の一刻みの工程(判断19)。
//! 基本刻みを整数nで細分し、細分1本の中で予測・接触・反復・速度再構成・速度段階・休止判定・刻み境界確定を回す。

#[cfg(test)]
mod acceptance_breach_reading;
#[cfg(test)]
mod acceptance_tally;
mod pipeline_body_rows;
mod pipeline_contact_batch;
mod pipeline_def;
mod pipeline_error;
mod pipeline_handover;
mod pipeline_history;
mod pipeline_solve_body;
mod pipeline_solve_static;
mod pipeline_solver;
mod pipeline_space;
mod pipeline_static_rows;
mod pipeline_step;
mod pipeline_substep;
mod pipeline_velocity;
mod pipeline_velocity_body;
mod solver_gauge;
#[cfg(test)]
mod stage_a3;
mod step_actions;
mod substep_first_impulse;
mod substep_placement;
mod substep_predict;
mod substep_rest_judgment;
mod tentative_multipliers;
#[path = "接触の品質と時間の構成値の定義.rs"]
mod 接触の品質と時間の構成値の定義;

#[cfg(test)]
mod contact_test_pipeline_scene;
#[cfg(test)]
mod island_wake_tests;
#[cfg(test)]
mod pipeline_fixture;
#[cfg(test)]
mod pipeline_tests;
#[cfg(test)]
mod query_origin_selection_tests;
#[cfg(test)]
mod rest_time_invariance_tests;
#[cfg(test)]
mod side_by_side_fixture;
#[cfg(test)]
mod side_by_side_rest_record;
#[cfg(test)]
mod side_by_side_rest_tests;
#[cfg(test)]
mod stacked_slope_cone_record;
#[cfg(test)]
mod stacked_slope_cone_tally;
#[cfg(test)]
mod stacked_slope_fixture;
#[cfg(test)]
mod stacked_slope_probe;
#[cfg(test)]
mod stacked_slope_record;
#[cfg(test)]
mod stacked_slope_spec;
#[cfg(test)]
mod stacked_slope_tests;
#[cfg(test)]
mod substep_impulse_tests;
#[cfg(test)]
mod tower_eigen_distribution_record;
#[cfg(test)]
mod tower_fixture;
#[cfg(test)]
mod tower_gap_record;
#[cfg(test)]
mod tower_invariance_tests;
#[cfg(test)]
mod tower_manifold_size_record;
#[cfg(test)]
mod tower_margin_point_record;
#[cfg(test)]
mod tower_rest_condition_record;
#[cfg(test)]
mod tower_rest_probe;
#[cfg(test)]
mod tower_rest_tests;
#[cfg(test)]
mod tower_row_admission_record;
#[cfg(test)]
mod tower_run_tally;
#[cfg(test)]
mod tower_standing_tests;
#[cfg(test)]
mod tower_substep_count_tests;
#[cfg(test)]
mod transition_discard_tests;
#[cfg(test)]
mod transition_history_probe;

pub use pipeline_def::剛体の接触の一刻みの工程;
pub use pipeline_error::接触の工程Error;
pub use pipeline_history::接触履歴の保持;
pub use pipeline_solver::接触の解法ソルバー;
pub use pipeline_space::接触の空間と世界;
pub use 接触の品質と時間の構成値の定義::接触の品質と時間の構成値;
