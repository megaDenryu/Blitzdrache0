//! 接触の履歴(判断16)。参加者の組ごとに、接触1点の静止摩擦の錨と前の細分の接触法線を鍵の昇順の一覧で保ち、
//! 細分ごとに新しい接触点集合の鍵と併走して継続と終了と開始へ分ける。乗数は引き継がない(暖機はしない)。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断16: 接触の履歴は参加者の組ごとに特徴の識別を鍵に全順序の併走で対応付け、暖機はしない」

#[path = "history/continuation_record.rs"]
mod continuation_record;
#[path = "history/correspondence.rs"]
mod correspondence;
#[path = "history/entry.rs"]
mod entry;
#[path = "history/error.rs"]
mod error;
#[path = "history/kinds.rs"]
mod kinds;
#[path = "history/剛体と静的世界の接触の鍵def.rs"]
mod 剛体と静的世界の接触の鍵def;
#[path = "history/剛体どうしの接触の鍵def.rs"]
mod 剛体どうしの接触の鍵def;
#[cfg(test)]
#[path = "history/履歴の対応tests.rs"]
mod 履歴の対応tests;
#[cfg(test)]
#[path = "history/履歴の対応test準備.rs"]
mod 履歴の対応test準備;
#[path = "history/接触の履歴def.rs"]
mod 接触の履歴def;

pub use continuation_record::接触の継続の記録;
pub use correspondence::{接触の併走の結果, 接触の対応付け};
pub use entry::接触の履歴の項目;
pub use error::接触の履歴の併走Error;
pub use kinds::{
    剛体と静的世界の接触の履歴, 剛体と静的世界の接触の履歴の項目, 剛体と静的世界の接触の継続の記録, 剛体どうしの接触の履歴, 剛体どうしの接触の履歴の項目, 剛体どうしの接触の継続の記録
};
pub use 剛体と静的世界の接触の鍵def::剛体と静的世界の接触の鍵;
pub use 剛体どうしの接触の鍵def::剛体どうしの接触の鍵;
pub use 接触の履歴def::接触の履歴;
