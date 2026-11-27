//! 薔薇の葉と棘の絵、および棘の定義。

#[path = "薔薇の葉def.rs"]
mod 薔薇の葉def;
#[path = "薔薇の棘def.rs"]
mod 薔薇の棘def;

pub use 薔薇の葉def::薔薇の葉;
pub use 薔薇の棘def::薔薇の棘;
