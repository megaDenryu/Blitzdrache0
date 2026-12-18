//! @explain @external 色と塗り。色・ミュシャのリトグラフの色・配色点・線形と放射のグラデーション・塗りの色を持つ。
//!
//! グラデーションは Canvas の `createLinearGradient` と `createRadialGradient` のコピーであり、座標は、塗る操作か線を引く操作がその時点で持つ変換の行列で解釈する。

#[path = "色/リトグラフの色.rs"]
pub mod リトグラフの色;
#[path = "色/塗りの色def.rs"]
mod 塗りの色def;
#[path = "色/放射グラデーションdef.rs"]
mod 放射グラデーションdef;
#[path = "色/線形グラデーションdef.rs"]
mod 線形グラデーションdef;
#[path = "色/色def.rs"]
mod 色def;
#[path = "色/配色点def.rs"]
mod 配色点def;
#[path = "色/配色点list.rs"]
mod 配色点list;

pub use 塗りの色def::塗りの色;
pub use 放射グラデーションdef::放射グラデーション;
pub use 線形グラデーションdef::線形グラデーション;
pub use 色def::色;
pub use 配色点def::配色点;
pub use 配色点list::配色点List;
