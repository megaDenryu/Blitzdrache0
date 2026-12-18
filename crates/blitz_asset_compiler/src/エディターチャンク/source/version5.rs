//! @explain 形式版5は地形と散布の設計データを同じチャンクに束ねる。

use serde::Deserialize;

use super::scatter::散布の群ソース;
use super::エディターチャンクソース;
use super::エディターチャンクソースのファイルdef::エディターチャンクソースのファイル;
use super::地表材質の重みのソースdef::地表材質の重みのソース;
use crate::error::アセットのコンパイルError;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 形式版5のエディターチャンクソース {
    #[serde(rename = "形式版")]
    _形式版: u32,
    高さ格子: String,
    地表材質の重み格子: String,
    散布の群一覧: Vec<散布の群ソース>,
}

impl 形式版5のエディターチャンクソース {
    pub(super) fn try_intoエディターチャンクソース(self, ファイル: &エディターチャンクソースのファイル<'_>) -> Result<エディターチャンクソース, アセットのコンパイルError> {
        let 重みのパス = ファイル.try_直下の相対パスを解決する(&self.地表材質の重み格子)?;
        エディターチャンクソース::try_組み立てる(ファイル.try_直下の相対パスを解決する(&self.高さ格子)?, 地表材質の重みのソース::new(重みのパス), self.散布の群一覧, ファイル)
    }
}
