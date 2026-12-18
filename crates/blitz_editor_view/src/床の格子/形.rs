//! @explain 床の格子の形: 格子を置く面と升目の間隔と中心を、前の描画の置き方と今の視点から求め、ワールドの線分にする幾何。egui も描画も知らない。

#[path = "形/格子の線def.rs"]
mod 格子の線def;
#[path = "形/格子の置き方def.rs"]
mod 格子の置き方def;
#[path = "形/格子の間隔def.rs"]
mod 格子の間隔def;
#[path = "形/格子の面def.rs"]
mod 格子の面def;

pub use 格子の線def::格子の線;
use 格子の線def::格子の線Kind;
pub use 格子の置き方def::格子の置き方;
use 格子の間隔def::格子の間隔;
use 格子の面def::格子の面;
