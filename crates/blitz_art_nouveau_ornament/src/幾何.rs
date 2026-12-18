//! @explain @external 幾何。点・ずれ・角・幅と高さ・矩形・円・楕円の半径・三次曲線と、数え上げの番号を数に変える関数を持つ。
//!
//! 座標はモックのキャンバスの CSS ピクセルと同じ大きさであり、y は下向きである。角はラジアンで、画面の座標なので正の向きは時計回りに見える。

#[path = "幾何/ずれdef.rs"]
mod ずれdef;
#[path = "幾何/三次曲線def.rs"]
mod 三次曲線def;
#[path = "幾何/円def.rs"]
mod 円def;
#[path = "幾何/幅と高さdef.rs"]
mod 幅と高さdef;
#[path = "幾何/数え上げの番号.rs"]
pub mod 数え上げの番号;
#[path = "幾何/曲線の上の最寄りの位置def.rs"]
mod 曲線の上の最寄りの位置def;
#[path = "幾何/楕円の半径def.rs"]
mod 楕円の半径def;
#[path = "幾何/点def.rs"]
mod 点def;
#[path = "幾何/矩形def.rs"]
mod 矩形def;
#[path = "幾何/角def.rs"]
mod 角def;

pub use ずれdef::ずれ;
pub use 三次曲線def::三次曲線;
pub use 円def::円;
pub use 幅と高さdef::幅と高さ;
pub use 曲線の上の最寄りの位置def::曲線の上の最寄りの位置;
pub use 楕円の半径def::楕円の半径;
pub use 点def::点;
pub use 矩形def::矩形;
pub use 角def::角;
