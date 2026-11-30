//! ギズモの入力: どの種類のギズモを描くか(ギズモの操作Kind)と、上の層が渡す取っ手。

#[path = "入力/ギズモの取っ手def.rs"]
mod ギズモの取っ手def;
#[path = "入力/ギズモの操作kinddef.rs"]
mod ギズモの操作kinddef;

pub use ギズモの取っ手def::ギズモの取っ手;
pub use ギズモの操作kinddef::ギズモの操作Kind;
