//! 契約別のシェーダー束の差し替えの検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が起動と読み取りと判定を一続きに通すためである。
//! 3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! アセットの生成をここが持つのは、それが判定でも報告の読み取りでもないためである。
//! シェーダーの一時コピーの破れを選択肢で内包するのは、その工程が別の入口の持ち物であり、破れの数え上げをそちらが持つためである。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use crate::acceptance::{判定Error, 検収Error};

#[derive(Debug)]
pub(super) enum 契約別のシェーダー束の差し替えの検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    検証用アセットを生成できなかった,
    シェーダーの一時コピーを作れなかった(crate::シェーダーの複写::シェーダーの一時コピーの生成Error),
}

impl std::error::Error for 契約別のシェーダー束の差し替えの検収Error {}

impl From<検収Error> for 契約別のシェーダー束の差し替えの検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 契約別のシェーダー束の差し替えの検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
