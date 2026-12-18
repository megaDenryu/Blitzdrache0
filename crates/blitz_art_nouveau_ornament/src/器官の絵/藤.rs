//! @explain 藤の花と葉の絵、および房の茎の定義。

#[path = "藤/藤の房def.rs"]
mod 藤の房def;
#[path = "藤/藤の花def.rs"]
mod 藤の花def;
#[path = "藤/藤の葉def.rs"]
mod 藤の葉def;

pub use 藤の房def::藤の房の設定;
pub use 藤の花def::藤の花;
pub use 藤の葉def::藤の葉;
