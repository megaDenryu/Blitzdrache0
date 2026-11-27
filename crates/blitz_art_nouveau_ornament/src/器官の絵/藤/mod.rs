//! 藤の花と葉の絵、および房の茎の定義。

#[path = "藤の花def.rs"]
mod 藤の花def;
#[path = "藤の葉def.rs"]
mod 藤の葉def;
#[path = "房.rs"]
mod 房;

pub use 藤の花def::藤の花;
pub use 藤の葉def::藤の葉;
pub use 房::{藤の房, 藤の房の設定};
