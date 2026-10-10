//! 布(cloth): XPBDシミュレーション用のグリッドメッシュ生成(判断52)と、布の構造とせん断の距離拘束(Issue #36)と曲げ拘束(Issue #38)を
//! 本来のXPBD(コンプライアンスとラグランジュ乗数を持つ正典式)で解くための物性・彩色済み拘束・CPUの参照計算。

#[path = "cloth/曲げ拘束def.rs"]
mod 曲げ拘束def;
#[path = "cloth/曲げ拘束への写像.rs"]
mod 曲げ拘束への写像;
#[path = "cloth/布の彩色済み拘束def.rs"]
mod 布の彩色済み拘束def;
#[cfg(test)]
#[path = "cloth/布の彩色済み拘束tests.rs"]
mod 布の彩色済み拘束tests;
#[path = "cloth/data.rs"]
mod data;
#[path = "cloth/距離拘束def.rs"]
mod 距離拘束def;
#[path = "cloth/error.rs"]
mod error;
#[path = "cloth/generate.rs"]
mod generate;
#[cfg(test)]
#[path = "cloth/生成tests.rs"]
mod 生成tests;
#[path = "cloth/拘束グラフへの写像.rs"]
mod 拘束グラフへの写像;
#[path = "cloth/格子の曲げ拘束.rs"]
mod 格子の曲げ拘束;
#[path = "cloth/格子の距離拘束.rs"]
mod 格子の距離拘束;
#[path = "cloth/格子の添字.rs"]
mod 格子の添字;
#[path = "cloth/格子の描画用インデックス.rs"]
mod 格子の描画用インデックス;
#[path = "cloth/格子の粒子.rs"]
mod 格子の粒子;
#[path = "cloth/添字の変換.rs"]
mod 添字の変換;
#[path = "cloth/material.rs"]
mod material;
#[path = "cloth/particle.rs"]
mod particle;
#[path = "cloth/reference.rs"]
mod reference;
#[cfg(test)]
#[path = "cloth/参照計算の曲げtests.rs"]
mod 参照計算の曲げtests;
#[cfg(test)]
#[path = "cloth/参照計算の床tests.rs"]
mod 参照計算の床tests;
#[cfg(test)]
#[path = "cloth/参照計算test準備.rs"]
mod 参照計算test準備;
#[cfg(test)]
#[path = "cloth/参照計算tests.rs"]
mod 参照計算tests;
#[path = "cloth/spec.rs"]
mod spec;

pub use 曲げ拘束def::曲げ拘束;
pub use 布の彩色済み拘束def::布の彩色済み拘束;
pub use data::布データ;
pub use 距離拘束def::{距離拘束, 距離拘束Kind};
pub use error::布の生成Error;
pub use generate::try_from布の生成条件;
pub use material::布の物性;
pub use particle::粒子;
pub use reference::{布の参照計算, 布の参照計算Error, 布の参照計算の条件, 曲げの違反の統計};
pub use spec::{布の敷き方, 布の生成条件, 既定一辺粒子数};
