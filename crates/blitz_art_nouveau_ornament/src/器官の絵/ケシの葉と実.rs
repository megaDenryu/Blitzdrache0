//! @explain ケシの葉と実の絵、および茎に付ける葉の定義。

#[path = "ケシの葉と実/ケシの実def.rs"]
mod ケシの実def;
#[path = "ケシの葉と実/ケシの葉def.rs"]
mod ケシの葉def;

pub use ケシの実def::ケシの実;
pub use ケシの葉def::{ケシの葉, 茎に付くケシの葉};
