//! @explain 月桂樹の葉と実の絵、および葉と実を並べる枝の定義。

#[path = "月桂樹/月桂樹の実def.rs"]
mod 月桂樹の実def;
#[path = "月桂樹/月桂樹の枝def.rs"]
mod 月桂樹の枝def;
#[path = "月桂樹/月桂樹の葉def.rs"]
mod 月桂樹の葉def;

pub use 月桂樹の実def::月桂樹の実;
pub use 月桂樹の枝def::月桂樹の枝の設定;
pub use 月桂樹の葉def::月桂樹の葉;
