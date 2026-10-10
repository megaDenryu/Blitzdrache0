//! 描画入力が空のフレームの布の検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が起動と読み取りと判定を一続きに通すためである。
//! 3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! アセットの生成とシェーダーの一時コピーをここが持つのは、どちらも判定でも報告の読み取りでもないためである。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use crate::acceptance::{判定Error, 検収Error};

#[derive(Debug)]
pub(super) enum 描画入力が空のフレームの布の検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    検証用アセットを生成できなかった,
    シェーダーの一時コピーを作れなかった(crate::シェーダーの複写::シェーダーの一時コピーの生成Error),
}

impl std::error::Error for 描画入力が空のフレームの布の検収Error {}

impl From<検収Error> for 描画入力が空のフレームの布の検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 描画入力が空のフレームの布の検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
