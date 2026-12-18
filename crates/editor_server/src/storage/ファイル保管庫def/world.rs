//! @explain @contract 大域世界の構造・高さ格子の読み書き。持つのは大域世界配下の2ファイルのパスだけであり、チャンク側のパスには触れない。

use blitz_file::絶対ファイルパス;

use super::jsonの入出力::{try_json構造体を保存する, try_json構造体を読む, try_バイナリを保存する, try_バイナリを読む};
use super::編集データディレクトリdef::編集データディレクトリ;
use crate::resource::{マザーハイトマップ, 大域世界構造};
use crate::storage::{保存要求Error, 正本ファイルのreadError};

#[derive(Clone)]
pub(super) struct 大域世界の保管係 {
    構造のファイル: 絶対ファイルパス,
    高さ格子のファイル: 絶対ファイルパス,
}

impl 大域世界の保管係 {
    pub(super) fn new(ディレクトリ: &編集データディレクトリ) -> Self {
        Self {
            構造のファイル: ディレクトリ.大域世界構造のファイル().clone(),
            高さ格子のファイル: ディレクトリ.大域世界高さ格子のファイル().clone(),
        }
    }

    /// @contract 保存済みのJSONを現在の型で読む。未知の欄を含む正本は拒む。
    pub(super) fn try_構造を読む(&self) -> Result<Option<大域世界構造>, 正本ファイルのreadError> {
        try_json構造体を読む(&self.構造のファイル)
    }

    pub(super) fn try_構造を検証して保存する(&self, データ: 大域世界構造) -> Result<(), 保存要求Error> {
        self.try_構造を読む()?;
        データ.check()?;
        try_json構造体を保存する(&self.構造のファイル, &データ)
    }

    pub(super) fn try_高さ格子を読む(&self) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
        try_バイナリを読む(&self.高さ格子のファイル)
    }

    pub(super) fn try_高さ格子を検証して保存する(&self, 格子: マザーハイトマップ) -> Result<(), 保存要求Error> {
        try_バイナリを保存する(&self.高さ格子のファイル, 格子.バイト列())
    }
}
