//! @purpose 目視見本の絵の撮影が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。
//!
//! 検収の器の破れと検収世界の用意の破れを選択肢で内包するのは、この入口が世界の用意と起動と読み取りを一続きに通すためである。
//! 2つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use crate::acceptance::検収Error;
use crate::世界の準備::検収世界の用意Error;

#[derive(Debug)]
pub(super) enum 目視見本の絵の撮影Error {
    検収の器が破れた(検収Error),
    目視見本世界を用意できなかった(検収世界の用意Error),
}

impl std::error::Error for 目視見本の絵の撮影Error {}

impl From<検収Error> for 目視見本の絵の撮影Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}
