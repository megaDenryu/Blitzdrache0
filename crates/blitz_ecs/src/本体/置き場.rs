//! 置き場: 個体構成要素置き場(疎な集合)・型を消した置き場・置き場の集まり。

#[path = "置き場/個体構成要素置き場def.rs"]
mod 個体構成要素置き場def;
#[path = "置き場/個体構成要素置き場listdef.rs"]
mod 個体構成要素置き場listdef;
#[path = "置き場/型を消した置き場def.rs"]
mod 型を消した置き場def;

pub use 個体構成要素置き場def::{個体構成要素の追加Error, 個体構成要素置き場};
pub(crate) use 個体構成要素置き場listdef::個体構成要素置き場List;
pub(crate) use 型を消した置き場def::{型を消した取り除きの結果, 型を消した置き場};
