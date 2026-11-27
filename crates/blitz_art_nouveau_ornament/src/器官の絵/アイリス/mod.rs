//! アイリスの花と葉の絵。

#[path = "アイリスの花def.rs"]
mod アイリスの花def;
#[path = "アイリスの葉def.rs"]
mod アイリスの葉def;
#[path = "花弁.rs"]
mod 花弁;
#[path = "蕾.rs"]
mod 蕾;

pub use アイリスの花def::アイリスの花;
pub use アイリスの葉def::アイリスの葉;
