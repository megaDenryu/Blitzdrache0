//! 縁の一致: 隣り合うチャンクの高さ格子が、重なる帯の全ての格子点で同じ高さを持つことを確かめる検査。
//! 高さ場へ貼り合わせる経路と、地形メッシュを焼く経路の両方がこの検査を通る。
//!
//! 帯1組の突き合わせは`band`、チャンクの集まり全体の走査は`pairwise`、ソースファイルから読んで検査する入口は
//! `source_check`が持つ。
//! 参照: `_doc/設計/大規模世界の生成と遠景.md`、`_doc/設計/地形とカメラ相対描画.md`

#[path = "縁の一致/band.rs"]
mod band;
#[path = "縁の一致/error.rs"]
mod error;
#[path = "縁の一致/pairwise.rs"]
mod pairwise;
#[path = "縁の一致/ソースの高さ格子の確認.rs"]
mod ソースの高さ格子の確認;
#[cfg(test)]
#[path = "縁の一致/ソースの高さ格子の確認tests.rs"]
mod ソースの高さ格子の確認tests;
#[cfg(test)]
#[path = "縁の一致/縁の一致tests.rs"]
mod 縁の一致tests;

pub use error::縁の一致の確認Error;
pub use pairwise::check隣り合うチャンクの重なり帯が一致すること;
pub use ソースの高さ格子の確認::checkソースの高さ格子の重なり帯が一致すること;
