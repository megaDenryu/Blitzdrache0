//! 高さ格子: 世界全体にひとつだけある大域サンプル格子から、チャンク1つ分の正方窓を切り出した高さの標本である。
//! 窓は隣接チャンクと重なる縁を持ち、境界の格子点でも中央差分の法線を同じ標本から計算できる。これにより隣接チャンクの境界の高さと法線が計算だけで一致する。
//! ここが持つのは値と切り出しだけであり、ファイルのバイト列への格納と復元はアセットコンパイラの`height_grid`が持つ。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「地形の表現」

#[path = "height_grid/cutout.rs"]
mod cutout;
#[path = "height_grid/error.rs"]
mod error;
#[path = "height_grid/grid.rs"]
mod grid;
#[path = "height_grid/specification.rs"]
mod specification;

pub use cutout::高さ格子を切り出す;
pub use error::高さ格子エラー;
pub use grid::高さ格子;
pub use specification::高さ格子諸元;
