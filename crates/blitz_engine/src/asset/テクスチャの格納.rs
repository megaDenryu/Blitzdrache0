//! テクスチャの格納の語彙。実行時形式がテクスチャの画素をどの符号化で運ぶかの宣言と、
//! ブロック圧縮の4x4の格子と、段の寸法から格納バイト数を求める算術をまとめて持つ。
//! 符号化そのものはアセットコンパイラの担当であり、この木には現れない。
//! 参照: `_doc/設計/テクスチャのブロック圧縮と縮小段生成.md`

#[path = "テクスチャの格納/ブロック格子def.rs"]
mod ブロック格子def;
#[path = "テクスチャの格納/テクスチャ格納バイト数の計算errordef.rs"]
mod テクスチャ格納バイト数の計算errordef;
#[path = "テクスチャの格納/format.rs"]
mod format;
#[cfg(test)]
#[path = "テクスチャの格納/格納形式tests.rs"]
mod 格納形式tests;
#[path = "テクスチャの格納/縮小段の寸法def.rs"]
mod 縮小段の寸法def;
#[path = "テクスチャの格納/縮小段の並びの確認.rs"]
mod 縮小段の並びの確認;
#[path = "テクスチャの格納/格納済みテクスチャdef.rs"]
mod 格納済みテクスチャdef;
#[path = "テクスチャの格納/格納済みテクスチャの生成errordef.rs"]
mod 格納済みテクスチャの生成errordef;
#[cfg(test)]
#[path = "テクスチャの格納/格納済みテクスチャtests.rs"]
mod 格納済みテクスチャtests;

pub use ブロック格子def::{ブロックの一辺の画素数, ブロック格子};
pub use テクスチャ格納バイト数の計算errordef::テクスチャ格納バイト数の計算Error;
pub use format::テクスチャ格納形式;
pub use 縮小段の寸法def::縮小段の寸法;
pub use 格納済みテクスチャdef::格納済みテクスチャ;
pub use 格納済みテクスチャの生成errordef::格納済みテクスチャの生成Error;
