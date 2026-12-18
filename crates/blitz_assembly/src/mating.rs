//! @purpose @contract @see 1つの噛み合わせの計算。2つの接合点が向かい合う配置を求め、既存の`個体配置`として返す。
//!
//! この束が知ってよいのは`joint`と`blitz_engine`の`個体配置`だけである。カタログも規則も知らない。
//! 部品が何であるかを知らずに、2つの接合点と親の配置だけから答えを出す。
//! 参照: `_doc/設計/部品カタログと接合点.md`「接合の定義」

mod child_scale;
mod error;
#[path = "mating/包含の確認.rs"]
mod 包含の確認;
#[path = "mating/向かい合う枠.rs"]
mod 向かい合う枠;
#[path = "mating/噛み合いの確認.rs"]
mod 噛み合いの確認;
#[path = "mating/子の原点.rs"]
mod 子の原点;
#[path = "mating/寸法の一致の確認.rs"]
mod 寸法の一致の確認;
#[path = "mating/接合def.rs"]
mod 接合def;
#[path = "mating/接合面の伸び率def.rs"]
mod 接合面の伸び率def;
#[path = "mating/接合面の実寸def.rs"]
mod 接合面の実寸def;
#[path = "mating/親の変換.rs"]
mod 親の変換;
#[path = "mating/面上の位置が中心かの確認.rs"]
mod 面上の位置が中心かの確認;

pub use error::接合の生成Error;
pub use 接合def::接合;
