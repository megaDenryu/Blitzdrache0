//! @explain 形式版5が参照する地表材質の格子を、高さ格子と同じ格子点数で読む。

use std::path::PathBuf;

use blitz_file::絶対ファイルパス;
use blitz_terrain_bake::地表材質の重み格子;

use crate::error::アセットのコンパイルError;
use crate::地表材質::weights::try_地表材質の重み格子を読み込む;

pub(super) struct 地表材質の重みのソース(絶対ファイルパス);

impl 地表材質の重みのソース {
    pub(super) fn new(ファイル: 絶対ファイルパス) -> Self {
        Self(ファイル)
    }

    /// @explain 増分の鍵へ渡す素材ファイル。
    pub(super) fn 開くファイルのパス(&self) -> PathBuf {
        self.0.外部の道具へ渡すパス().to_path_buf()
    }

    /// @contract 高さ格子と格子点の数が食い違うときは拒む。
    pub(super) fn try_重み格子を得る(&self, 高さ格子の格子点数: u32) -> Result<地表材質の重み格子, アセットのコンパイルError> {
        let 格子 = try_地表材質の重み格子を読み込む(&self.0)?;
        格子.check高さ格子の格子点数との一致(高さ格子の格子点数)?;
        Ok(格子)
    }
}
