//! @explain 種類は、クリップとシグナルが何を動かすかを決めるクリップの種類とシグナルの種類の契約と、名前で種類を探す登録簿を持つ。

#[path = "種類/クリップの種類def.rs"]
mod クリップの種類def;
#[path = "種類/シグナルの種類def.rs"]
mod シグナルの種類def;
#[path = "種類/種類のデータdef.rs"]
mod 種類のデータdef;
#[path = "種類/種類の名前def.rs"]
mod 種類の名前def;
#[path = "種類/種類の登録簿def.rs"]
mod 種類の登録簿def;

pub use クリップの種類def::クリップの種類;
pub use シグナルの種類def::シグナルの種類;
pub use 種類のデータdef::種類のデータ;
pub use 種類の名前def::{種類の名前, 種類の名前の生成Error};
pub use 種類の登録簿def::{呼び出しの適用Error, 種類の登録Error, 種類の登録簿};
