//! クラスタ多光源の検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が起動と読み取りと判定を一続きに通すためである。
//! 3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! 検収世界の用意と計測用の構築をここが持つのは、どちらも判定でも報告の読み取りでもないためである。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use crate::acceptance::{判定Error, 検収Error};
use crate::リリースビルド::計測用の構築Error;
use crate::世界の準備::検収世界の用意Error;

#[derive(Debug)]
pub(super) enum クラスタ多光源の検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    検収世界を用意できなかった(検収世界の用意Error),
    計測用の構築が失敗した(計測用の構築Error),
}

impl std::error::Error for クラスタ多光源の検収Error {}

impl From<検収Error> for クラスタ多光源の検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for クラスタ多光源の検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
