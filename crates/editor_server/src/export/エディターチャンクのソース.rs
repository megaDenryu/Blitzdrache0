//! @explain @purpose エディターチャンクの版付きソース。高さ格子と地表材質の重み格子と散布の群を、
//! 1つの明示的な入口から参照させる。
//!

use blitz_asset_compiler::エディターチャンク::エディターチャンクソースの形式版;
use serde::Serialize;

use self::scatter::散布の群ソース;
use super::error::書き出しError;

use crate::resource::散布の個体;

#[path = "エディターチャンクのソース/coordinates.rs"]
mod coordinates;
#[path = "エディターチャンクのソース/scatter.rs"]
mod scatter;

#[derive(Serialize)]
pub(super) struct エディターチャンクソース {
    形式版: u32,
    高さ格子: String,
    地表材質の重み格子: String,
    散布の群一覧: Vec<散布の群ソース>,
}

impl エディターチャンクソース {
    pub(super) fn try_組み立てる(高さ格子: String, 地表材質の重み格子: String, 散布の個体一覧: Vec<散布の個体>, チャンク一辺メートル: f32) -> Result<Self, 書き出しError> {
        let チャンク一辺 = f64::from(チャンク一辺メートル);
        Ok(Self {
            形式版: エディターチャンクソースの形式版,
            高さ格子,
            地表材質の重み格子,
            散布の群一覧: 散布の群ソース::try_fromエディターの個体一覧(散布の個体一覧, チャンク一辺)?,
        })
    }

    pub(super) fn try_整形済みjsonを作る(&self) -> Result<Vec<u8>, 書き出しError> {
        let mut バイト列 = serde_json::to_vec_pretty(self)?;
        バイト列.push(b'\n');
        Ok(バイト列)
    }
}
