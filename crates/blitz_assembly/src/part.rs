//! 部品とカタログ。1つの部品が持つ接合点の束と、全部品を集めた台帳を表す型を集める。
//!
//! この束は`joint`を知ってよいが、噛み合わせの計算(`mating`)も展開(`expansion`)も知らない。
//! カタログは全部品を読み終えるまで不変条件を検査できないため、組み立て器を通してのみ完成させる。
//! 参照: `_doc/設計/部品カタログと接合点.md`「部品カタログと展開器」

mod catalog;
mod definition;
mod error;
#[path = "part/収蔵部品def.rs"]
mod 収蔵部品def;
#[path = "part/角の変換.rs"]
mod 角の変換;
#[path = "part/部品の境界箱def.rs"]
mod 部品の境界箱def;
#[path = "part/部品の識別子.rs"]
mod 部品の識別子;
#[path = "part/部品カタログ組み立て器def.rs"]
mod 部品カタログ組み立て器def;

#[cfg(test)]
#[path = "part/向き付きの直方体tests.rs"]
mod 向き付きの直方体tests;
#[cfg(test)]
#[path = "part/部品tests.rs"]
mod 部品tests;
#[cfg(test)]
#[path = "part/部品test準備.rs"]
mod 部品test準備;

pub use catalog::{接合種別ごとの員数, 部品カタログ};
pub use definition::部品定義;
pub use error::{対の不足, 部品カタログの生成Error};
pub use 収蔵部品def::収蔵部品;
pub use 部品の境界箱def::{群ローカルの箱, 部品の境界箱};
pub use 部品の識別子::部品ID;
pub use 部品カタログ組み立て器def::部品カタログ組み立て器;
