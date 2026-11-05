//! 文書の形は、タイムラインとその部品(トラック・クリップ・シグナル)と、部品の位置を指す番号を持つ。

#[path = "文書の形/クリップdef.rs"]
mod クリップdef;
#[path = "文書の形/クリップの番号def.rs"]
mod クリップの番号def;
#[path = "文書の形/シグナルdef.rs"]
mod シグナルdef;
#[path = "文書の形/シグナルの番号def.rs"]
mod シグナルの番号def;
#[path = "文書の形/タイムラインdef.rs"]
mod タイムラインdef;
#[path = "文書の形/トラックdef.rs"]
mod トラックdef;
#[path = "文書の形/トラックの名前def.rs"]
mod トラックの名前def;
#[path = "文書の形/トラックの番号def.rs"]
mod トラックの番号def;

pub use クリップdef::クリップ;
pub use クリップの番号def::クリップの番号;
pub use シグナルdef::シグナル;
pub use シグナルの番号def::シグナルの番号;
pub use タイムラインdef::タイムライン;
pub use トラックdef::{トラック, トラックの生成Error};
pub use トラックの名前def::トラックの名前;
pub use トラックの番号def::トラックの番号;
