//! @explain 薔薇の葉と棘の絵、および棘の定義。

#[path = "薔薇の葉と棘/薔薇の棘def.rs"]
mod 薔薇の棘def;
#[path = "薔薇の葉と棘/薔薇の葉def.rs"]
mod 薔薇の葉def;

pub use 薔薇の棘def::{茎に付く薔薇の棘, 薔薇の棘};
pub use 薔薇の葉def::薔薇の葉;
