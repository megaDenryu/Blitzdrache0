//! @explain ギズモの形: 原点と取っ手の長さと軸の向きから、取っ手の画面の上の折れ線と、カーソルに近い取っ手を求める幾何。egui を知らない。

#[path = "形/ギズモの原点と取っ手の長さと軸の向きdef.rs"]
mod ギズモの原点と取っ手の長さと軸の向きdef;
#[path = "形/ギズモの図形def.rs"]
mod ギズモの図形def;
#[path = "形/ギズモの図形の生成error.rs"]
mod ギズモの図形の生成error;
#[path = "形/ギズモの線def.rs"]
mod ギズモの線def;
#[path = "形/画素の折れ線def.rs"]
mod 画素の折れ線def;

pub use ギズモの原点と取っ手の長さと軸の向きdef::ギズモの原点と取っ手の長さと軸の向き;
pub use ギズモの図形def::ギズモの図形;
pub use ギズモの図形の生成error::ギズモの図形の生成Error;
pub use ギズモの線def::ギズモの線;
pub use 画素の折れ線def::画素の折れ線;
