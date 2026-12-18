//! @explain @contract ブラシの輪の形: 影響半径と置く面から、円環と塗り円の三角形を作る純粋な幾何。egui を知らない。

#[path = "形/ブラシの範囲の輪def.rs"]
mod ブラシの範囲の輪def;
#[path = "形/ブラシの輪の三角形def.rs"]
mod ブラシの輪の三角形def;
#[path = "形/ブラシの輪の部分def.rs"]
mod ブラシの輪の部分def;
#[path = "形/輪の平面の上の変位def.rs"]
mod 輪の平面の上の変位def;

pub use ブラシの範囲の輪def::ブラシの範囲の輪;
pub use ブラシの輪の三角形def::ブラシの輪の三角形;
pub use ブラシの輪の部分def::ブラシの輪の部分;
pub use 輪の平面の上の変位def::輪の平面の上の変位;
