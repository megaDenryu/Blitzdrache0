//! 頂点量の診断の検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が起動と読み取りと判定を一続きに通すためである。
//! 3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! アセットの生成をここが持つのは、それが判定でも報告の読み取りでもないためである。
//! 診断世界を2つ焼くため、どちらの世界で焼けなかったかを選択肢が名指す。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use crate::acceptance::{判定Error, 検収Error};
use crate::アセット生成器::世界名;

#[derive(Debug)]
pub(super) enum 頂点量の診断の検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    検証用ソースアセットを生成できなかった,
    診断世界の実行時アセットを生成できなかった { 世界: 世界名 },
}

impl std::error::Error for 頂点量の診断の検収Error {}

impl From<検収Error> for 頂点量の診断の検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 頂点量の診断の検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
