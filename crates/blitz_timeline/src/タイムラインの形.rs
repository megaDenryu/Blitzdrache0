//! @explain タイムラインの形は、タイムラインとその部品(トラック・クリップ・シグナル)と、部品の位置を指す番号を持つ。

#[path = "タイムラインの形/クリップdef.rs"]
mod クリップdef;
#[path = "タイムラインの形/クリップの番号def.rs"]
mod クリップの番号def;
#[path = "タイムラインの形/シグナルdef.rs"]
mod シグナルdef;
#[path = "タイムラインの形/シグナルの番号def.rs"]
mod シグナルの番号def;
#[path = "タイムラインの形/タイムラインdef.rs"]
mod タイムラインdef;
#[path = "タイムラインの形/トラックdef.rs"]
mod トラックdef;
#[path = "タイムラインの形/トラックの名前def.rs"]
mod トラックの名前def;
#[path = "タイムラインの形/トラックの番号def.rs"]
mod トラックの番号def;

pub use クリップdef::クリップ;
pub use クリップの番号def::クリップの番号;
pub use シグナルdef::シグナル;
pub use シグナルの番号def::シグナルの番号;
pub use タイムラインdef::タイムライン;
pub use トラックdef::{トラック, トラックの生成Error};
pub use トラックの名前def::トラックの名前;
pub use トラックの番号def::トラックの番号;
