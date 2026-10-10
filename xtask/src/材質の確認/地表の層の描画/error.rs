//! 地表の層の重ね合わせの検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`multi_material_draw/error.rs`に倣う。
//!
//! 検収用の世界を書き出す破れをこの型が持つのは、この入口が判定の材料になる世界を自分で組み立てるためである。
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use blitz_asset_compiler::地表材質の重み格子エラー;
use blitz_file::名前の生成Error;

use crate::acceptance::{判定Error, 検収Error};

#[derive(Debug)]
pub(super) enum 地表の層の検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    世界のソースを書き出せなかった(String),
    実行時アセットを焼けなかった,
}

impl std::error::Error for 地表の層の検収Error {}

impl From<検収Error> for 地表の層の検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 地表の層の検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}

impl From<地表材質の重み格子エラー> for 地表の層の検収Error {
    fn from(破れ: 地表材質の重み格子エラー) -> Self {
        Self::世界のソースを書き出せなかった(破れ.to_string())
    }
}

// 検収用の世界のチャンクのファイルの名前と、条件ごとの置き場の名前は、どれも書き出すための名前であるため、名前の破れは書き出しの破れとして数える。
impl From<名前の生成Error> for 地表の層の検収Error {
    fn from(理由: 名前の生成Error) -> Self {
        Self::世界のソースを書き出せなかった(理由.to_string())
    }
}
