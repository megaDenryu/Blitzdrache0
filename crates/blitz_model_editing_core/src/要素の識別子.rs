//! 要素の識別子: メッシュの頂点と面を、由来から決まる値で指す。
//! 由来とは、どの層の操作が(生成操作)、元のどの要素から(元の要素の並び)、どういう役で(役)作ったかの組である。下の層の要素の数が変わっても、同じ意味の要素は同じ識別子を保つ。
//! 辺は識別子を持たず、両端の頂点の識別子の組で指す。識別子は浮動小数点の値を持たず、等しさ・順序・ハッシュを持つ。入れ子になる由来は `Arc` で共有する。

#[path = "要素の識別子/元の要素def.rs"]
mod 元の要素def;
#[path = "要素の識別子/箱の中の操作の番号def.rs"]
mod 箱の中の操作の番号def;
#[path = "要素の識別子/要素の生成操作def.rs"]
mod 要素の生成操作def;
#[path = "要素の識別子/辺の両端def.rs"]
mod 辺の両端def;
#[path = "要素の識別子/辺の両端の生成errordef.rs"]
mod 辺の両端の生成errordef;
#[path = "要素の識別子/面の役def.rs"]
mod 面の役def;
#[path = "要素の識別子/面の由来def.rs"]
mod 面の由来def;
#[path = "要素の識別子/面の識別子def.rs"]
mod 面の識別子def;
#[path = "要素の識別子/頂点の役def.rs"]
mod 頂点の役def;
#[path = "要素の識別子/頂点の由来def.rs"]
mod 頂点の由来def;
#[path = "要素の識別子/頂点の識別子def.rs"]
mod 頂点の識別子def;

pub use 元の要素def::元の要素;
pub use 箱の中の操作の番号def::箱の中の操作の番号;
pub use 要素の生成操作def::要素の生成操作;
pub use 辺の両端def::辺の両端;
pub use 辺の両端の生成errordef::辺の両端の生成Error;
pub use 面の役def::面の役;
pub use 面の由来def::面の由来;
pub use 面の識別子def::面の識別子;
pub use 頂点の役def::頂点の役;
pub use 頂点の由来def::頂点の由来;
pub use 頂点の識別子def::頂点の識別子;
