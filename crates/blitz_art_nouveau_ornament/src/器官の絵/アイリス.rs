//! @explain アイリスの花と葉の絵。

#[path = "アイリス/アイリスの花def.rs"]
mod アイリスの花def;
#[path = "アイリス/アイリスの葉def.rs"]
mod アイリスの葉def;
#[path = "アイリス/花弁.rs"]
mod 花弁;
#[path = "アイリス/蕾.rs"]
mod 蕾;

pub use アイリスの花def::アイリスの花;
pub use アイリスの葉def::{アイリスの葉, 茎に付くアイリスの葉};
