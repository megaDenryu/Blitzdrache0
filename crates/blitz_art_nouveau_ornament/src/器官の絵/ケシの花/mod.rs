//! ケシの花の絵と葉を備えた花の茎。

#[path = "ケシの花def.rs"]
mod ケシの花def;
#[path = "花の芯.rs"]
mod 花の芯;
#[path = "花弁.rs"]
mod 花弁;
#[path = "茎.rs"]
mod 茎;
#[path = "蕾.rs"]
mod 蕾;

pub use ケシの花def::ケシの花;
pub use 茎::ケシの花の茎;
