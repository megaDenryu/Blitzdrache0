//! 件数を変えた並びの対の検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`village_draw/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れと世界の用意の破れを選択肢で内包するのは、この入口が焼き付けと起動と読み取りと判定を
//! 一続きに通すためである。段ごとに別の型で返すと、通す側が段ごとに変換を書くことになる。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use crate::acceptance::{判定Error, 検収Error};
use crate::アセット生成器::生成器の起動Error;
use crate::世界の準備::検収世界の用意Error;

#[derive(Debug)]
pub(in crate::部品の並びの描画) enum 部品で組んだ並びの検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    検収世界を用意できなかった(検収世界の用意Error),
    アセットを焼けなかった(生成器の起動Error),
    ソースアセットを生成できなかった,
    前回の焼き上がりを消せなかった(std::io::Error),
}

impl std::error::Error for 部品で組んだ並びの検収Error {}

impl From<検収Error> for 部品で組んだ並びの検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 部品で組んだ並びの検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}

impl From<生成器の起動Error> for 部品で組んだ並びの検収Error {
    fn from(破れ: 生成器の起動Error) -> Self {
        Self::アセットを焼けなかった(破れ)
    }
}
