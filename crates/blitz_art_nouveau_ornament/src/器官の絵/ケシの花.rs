//! ケシの花の絵と葉を備えた花の茎。

#[path = "ケシの花/ケシの花def.rs"]
mod ケシの花def;
#[path = "ケシの花/花の芯.rs"]
mod 花の芯;
#[path = "ケシの花/花弁.rs"]
mod 花弁;
#[path = "ケシの花/茎.rs"]
mod 茎;
#[path = "ケシの花/蕾.rs"]
mod 蕾;

pub use ケシの花def::ケシの花;
pub use 茎::ケシの花の茎;
