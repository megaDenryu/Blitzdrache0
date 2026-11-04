//! 文書の形は、タイムラインとその部品(トラック・箱・印)と、部品の位置を指す番号を持つ。

#[path = "文書の形/タイムラインdef.rs"]
mod タイムラインdef;
#[path = "文書の形/トラックdef.rs"]
mod トラックdef;
#[path = "文書の形/トラックの名前def.rs"]
mod トラックの名前def;
#[path = "文書の形/トラックの番号def.rs"]
mod トラックの番号def;
#[path = "文書の形/印def.rs"]
mod 印def;
#[path = "文書の形/印の番号def.rs"]
mod 印の番号def;
#[path = "文書の形/箱def.rs"]
mod 箱def;
#[path = "文書の形/箱の番号def.rs"]
mod 箱の番号def;

pub use タイムラインdef::タイムライン;
pub use トラックdef::{トラック, トラックの生成Error};
pub use トラックの名前def::トラックの名前;
pub use トラックの番号def::トラックの番号;
pub use 印def::印;
pub use 印の番号def::印の番号;
pub use 箱def::箱;
pub use 箱の番号def::箱の番号;
