//! 個体の識別と生存: 実行時個体ID・個体の生存状態・生存台帳とそのスロットとエラー。

#[path = "個体の識別と生存/ゲーム世界の実行時個体iddef.rs"]
mod ゲーム世界の実行時個体iddef;
#[path = "個体の識別と生存/個体の生存状態def.rs"]
mod 個体の生存状態def;
#[path = "個体の識別と生存/生存台帳def.rs"]
mod 生存台帳def;
#[path = "個体の識別と生存/生存台帳のスロットdef.rs"]
mod 生存台帳のスロットdef;
#[path = "個体の識別と生存/生存台帳の書き換えerrordef.rs"]
mod 生存台帳の書き換えerrordef;

pub use ゲーム世界の実行時個体iddef::ゲーム世界の実行時個体ID;
pub use 個体の生存状態def::個体の生存状態;
pub use 生存台帳def::生存台帳;
pub use 生存台帳の書き換えerrordef::生存台帳の書き換えError;
