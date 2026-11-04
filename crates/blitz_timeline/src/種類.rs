//! 種類は、箱と印が何を動かすかを決める箱の種類と印の種類の契約と、名前で種類を探す登録簿を持つ。

#[path = "種類/印の種類def.rs"]
mod 印の種類def;
#[path = "種類/種類のデータdef.rs"]
mod 種類のデータdef;
#[path = "種類/種類の名前def.rs"]
mod 種類の名前def;
#[path = "種類/種類の登録簿def.rs"]
mod 種類の登録簿def;
#[path = "種類/箱の種類def.rs"]
mod 箱の種類def;

pub use 印の種類def::印の種類;
pub use 種類のデータdef::種類のデータ;
pub use 種類の名前def::{種類の名前, 種類の名前の生成Error};
pub use 種類の登録簿def::{呼び出しの適用Error, 種類の登録Error, 種類の登録簿};
pub use 箱の種類def::箱の種類;
