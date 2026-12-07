//! 色と塗り。色・ミュシャのリトグラフの色・色の止まり・線形と放射の色の傾き・塗りの色を持つ。
//!
//! 色の傾きは Canvas の `createLinearGradient` と `createRadialGradient` の写しであり、座標は、塗る操作か線を引く操作がその時点で持つ変換の行列で解釈する。

#[path = "色/塗りの色def.rs"]
mod 塗りの色def;
#[path = "色/放射の色の傾きdef.rs"]
mod 放射の色の傾きdef;
#[path = "色/リトグラフの色.rs"]
pub mod リトグラフの色;
#[path = "色/線形の色の傾きdef.rs"]
mod 線形の色の傾きdef;
#[path = "色/色def.rs"]
mod 色def;
#[path = "色/色の止まりdef.rs"]
mod 色の止まりdef;
#[path = "色/色の止まりlistdef.rs"]
mod 色の止まりlistdef;

pub use 塗りの色def::塗りの色;
pub use 放射の色の傾きdef::放射の色の傾き;
pub use 線形の色の傾きdef::線形の色の傾き;
pub use 色def::色;
pub use 色の止まりdef::色の止まり;
pub use 色の止まりlistdef::色の止まりList;
