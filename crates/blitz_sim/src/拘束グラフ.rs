//! 拘束グラフ: 点自由度の集まりと、それらを結ぶ距離拘束の集まり(判断4の密なバッチの最小形)。
//! GPUの並列方式の計測(Issue #35)が題材にする2種類のグラフ(規則格子・不規則)の生成と、
//! 方式ごとの前計算(グラフ彩色・点ごとの隣接表)と、正典式で同じ反復を回すCPUの参照計算をここが持つ。
//! 目標拘束のバッチ(点を外から与えた目標へ一致させる拘束の密なバッチ。固定・アタッチ・掴む)もここが持つ(Issue #37)。
//! 曲げ拘束のバッチ(共有する辺の2点と翼の2点の二面角の拘束の密なバッチ)とその彩色もここが持つ(Issue #38)。
//! 参照: `_doc/設計/XPBD共通拘束基盤.md`「判断7」、`_doc/計画/ユビキタス言語.md`「XPBD共通拘束基盤の語彙」。

#[path = "拘束グラフ/acceleration.rs"]
mod acceleration;
#[path = "拘束グラフ/adjacency.rs"]
mod adjacency;
#[cfg(test)]
#[path = "拘束グラフ/隣接表tests.rs"]
mod 隣接表tests;
#[path = "拘束グラフ/bending_batch.rs"]
mod bending_batch;
#[path = "拘束グラフ/曲げ拘束の彩色def.rs"]
mod 曲げ拘束の彩色def;
#[cfg(test)]
#[path = "拘束グラフ/曲げ拘束の彩色tests.rs"]
mod 曲げ拘束の彩色tests;
#[path = "拘束グラフ/coloring.rs"]
mod coloring;
#[cfg(test)]
#[path = "拘束グラフ/彩色tests.rs"]
mod 彩色tests;
#[path = "拘束グラフ/拘束添字def.rs"]
mod 拘束添字def;
#[path = "拘束グラフ/error.rs"]
mod error;
#[path = "拘束グラフ/graph.rs"]
mod graph;
#[path = "拘束グラフ/grid.rs"]
mod grid;
#[cfg(test)]
#[path = "拘束グラフ/格子tests.rs"]
mod 格子tests;
#[path = "拘束グラフ/添字付き距離拘束def.rs"]
mod 添字付き距離拘束def;
#[path = "拘束グラフ/添字付き目標拘束def.rs"]
mod 添字付き目標拘束def;
#[path = "拘束グラフ/irregular.rs"]
mod irregular;
#[cfg(test)]
#[path = "拘束グラフ/不規則グラフtests.rs"]
mod 不規則グラフtests;
#[path = "拘束グラフ/点添字def.rs"]
mod 点添字def;
#[path = "拘束グラフ/点自由度の初期状態def.rs"]
mod 点自由度の初期状態def;
#[path = "拘束グラフ/reference.rs"]
mod reference;
#[cfg(test)]
#[path = "拘束グラフ/参照計算tests.rs"]
mod 参照計算tests;
#[path = "拘束グラフ/target_batch.rs"]
mod target_batch;
#[cfg(test)]
#[path = "拘束グラフ/target_batch_tests.rs"]
mod target_batch_tests;
#[path = "拘束グラフ/目標拘束添字def.rs"]
mod 目標拘束添字def;
#[path = "拘束グラフ/目標拘束の目標def.rs"]
mod 目標拘束の目標def;
#[cfg(test)]
#[path = "拘束グラフ/拘束グラフtest準備.rs"]
mod 拘束グラフtest準備;

pub use acceleration::一様な加速度;
pub use adjacency::{点ごとの拘束の隣接表, 隣接の側, 隣接の項目};
pub use bending_batch::{曲げ拘束のバッチ, 添字付き曲げ拘束};
pub use 曲げ拘束の彩色def::{曲げの色の区間, 曲げ拘束の彩色, 曲げ拘束添字};
pub use coloring::{グラフ彩色, 色の区間};
pub use 拘束添字def::拘束添字;
pub use error::拘束グラフの生成Error;
pub use graph::拘束グラフ;
pub use grid::{try_規則格子の拘束グラフを作る, 規則格子の生成条件};
pub use 添字付き距離拘束def::添字付き距離拘束;
pub use 添字付き目標拘束def::添字付き目標拘束;
pub use irregular::{try_不規則な拘束グラフを作る, 不規則グラフの生成条件};
pub use 点添字def::点添字;
pub use 点自由度の初期状態def::点自由度の初期状態;
pub use reference::{反復の更新の順序, 同時の緩和係数, 拘束グラフの参照計算, 拘束違反の二乗平均平方根, 拘束違反の平均};
pub use target_batch::目標拘束のバッチ;
pub use 目標拘束添字def::目標拘束添字;
pub use 目標拘束の目標def::{目標拘束の有効, 目標拘束の目標};
