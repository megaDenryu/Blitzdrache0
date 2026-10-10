//! 布(cloth): XPBDシミュレーション用のグリッドメッシュ生成(判断52)と、布の構造とせん断の距離拘束(Issue #36)と曲げ拘束(Issue #38)を
//! 本来のXPBD(コンプライアンスとラグランジュ乗数を持つ正典式)で解くための物性・彩色済み拘束・CPUの参照計算。

mod bending_constraint;
mod bending_mapping;
mod colored_constraints;
#[cfg(test)]
mod colored_constraints_tests;
mod data;
mod distance_constraint;
mod error;
mod generate;
#[cfg(test)]
mod generate_tests;
mod graph_mapping;
mod grid_bending_constraints;
mod grid_constraints;
mod grid_index;
mod grid_indices;
mod grid_particles;
mod index_convert;
mod material;
mod particle;
mod reference;
#[cfg(test)]
mod reference_bending_tests;
#[cfg(test)]
mod reference_floor_tests;
#[cfg(test)]
mod reference_test_fixtures;
#[cfg(test)]
mod reference_tests;
mod spec;

pub use bending_constraint::曲げ拘束;
pub use colored_constraints::布の彩色済み拘束;
pub use data::布データ;
pub use distance_constraint::{距離拘束, 距離拘束Kind};
pub use error::布の生成Error;
pub use generate::try_from布の生成条件;
pub use material::布の物性;
pub use particle::粒子;
pub use reference::{布の参照計算, 布の参照計算の条件, 布の参照計算Error, 曲げの違反の統計};
pub use spec::{布の敷き方, 布の生成条件, 既定一辺粒子数};
