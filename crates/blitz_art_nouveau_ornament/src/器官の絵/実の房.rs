//! @explain 実の房の絵と柄の定義。

#[path = "実の房/実.rs"]
mod 実;
#[path = "実の房/実の房def.rs"]
mod 実の房def;
#[path = "実の房/柄.rs"]
mod 柄;

pub use 実の房def::実の房;
pub use 柄::{実の房の定義, 実の房の柄};
