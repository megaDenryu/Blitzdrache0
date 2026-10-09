//! 距離区分の継ぎ目の検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が起動と読み取りと判定を一続きに通すためである。
//! 3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! アセットの生成をここが持つのは、それが判定でも報告の読み取りでもないためである。
//! 人が読む1文へ写すのは`display`が持つ。

mod display;

use crate::acceptance::{判定の破れ, 検収エラー};

#[derive(Debug)]
pub(super) enum 距離区分の継ぎ目の検収Error {
    検収の器が破れた(検収エラー),
    判定が破れた(判定の破れ),
    検証用アセットを生成できなかった,
    引数が不正(String),
    由来を書けなかった { パス: blitz_file::絶対ファイルパス, 誤り: std::io::Error },
}

impl std::error::Error for 距離区分の継ぎ目の検収Error {}

impl From<検収エラー> for 距離区分の継ぎ目の検収Error {
    fn from(破れ: 検収エラー) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定の破れ> for 距離区分の継ぎ目の検収Error {
    fn from(破れ: 判定の破れ) -> Self {
        Self::判定が破れた(破れ)
    }
}
