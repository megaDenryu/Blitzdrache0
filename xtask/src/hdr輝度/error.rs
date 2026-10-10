//! 圧縮前の輝度分布の計測が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が起動と読み戻しと判定と生値の書き出しを
//! 一続きに通すためである。4つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! 判定でも報告の読み取りでもない破れをここが持つのは、目視見本世界の用意と生値の書き出しと
//! 百分位の添字の組み立てが、どれも判定の外側の工程だからである。目視見本世界の用意だけ理由を文で持つのは、
//! その工程が別の入口の持ち物であり、失敗の種類をこちらで数え上げられないためである。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use blitz_file::絶対ファイルパス;

use crate::acceptance::{判定Error, 検収Error};

#[derive(Debug)]
pub(super) enum 圧縮前の輝度分布の計測Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    目視見本世界を用意できなかった(crate::世界の準備::検収世界の用意Error),
    画素数が数へ収まらない { 呼び名: &'static str, 画素数: usize },
    パーセンタイル値を採れなかった { 順位: f32, 件数: usize }, // 件数を確かめた後で値なしが返った。到達すれば件数の数え方と標本列の長さが食い違っている
    生値を書けなかった { パス: 絶対ファイルパス, 誤り: std::io::Error },
}

impl std::error::Error for 圧縮前の輝度分布の計測Error {}

impl From<検収Error> for 圧縮前の輝度分布の計測Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 圧縮前の輝度分布の計測Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}
