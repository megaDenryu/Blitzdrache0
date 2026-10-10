//! 1つの噛み合わせの計算。2つの接合点が向かい合う配置を求め、既存の`個体配置`として返す。
//!
//! この束が知ってよいのは`joint`と`blitz_engine`の`個体配置`だけである。カタログも規則も知らない。
//! 部品が何であるかを知らずに、2つの接合点と親の配置だけから答えを出す。
//! 参照: `_doc/設計/部品カタログと接合点.md`「接合の定義」

#[path = "mating/面上の位置が中心かの確認.rs"]
mod 面上の位置が中心かの確認;
#[path = "mating/子の原点.rs"]
mod 子の原点;
mod child_scale;
#[path = "mating/包含の確認.rs"]
mod 包含の確認;
mod error;
#[path = "mating/向かい合う枠.rs"]
mod 向かい合う枠;
#[path = "mating/噛み合いの確認.rs"]
mod 噛み合いの確認;
#[path = "mating/接合def.rs"]
mod 接合def;
#[path = "mating/親の変換.rs"]
mod 親の変換;
#[path = "mating/接合面の実寸def.rs"]
mod 接合面の実寸def;
#[path = "mating/寸法の一致の確認.rs"]
mod 寸法の一致の確認;

#[cfg(test)]
#[path = "mating/煙突の配置tests.rs"]
mod 煙突の配置tests;
#[cfg(test)]
mod derived_scale_tests;
#[cfg(test)]
#[path = "mating/床の配置tests.rs"]
mod 床の配置tests;
#[cfg(test)]
#[path = "mating/接合test準備.rs"]
mod 接合test準備;
#[cfg(test)]
#[path = "mating/接合の棄却tests.rs"]
mod 接合の棄却tests;
#[cfg(test)]
#[path = "mating/接合tests.rs"]
mod 接合tests;
#[cfg(test)]
#[path = "mating/法線方向のずらしtests.rs"]
mod 法線方向のずらしtests;
#[cfg(test)]
#[path = "mating/出窓の配置tests.rs"]
mod 出窓の配置tests;
#[cfg(test)]
#[path = "mating/回転した根tests.rs"]
mod 回転した根tests;

pub use error::接合の生成Error;
pub use 接合def::接合;
