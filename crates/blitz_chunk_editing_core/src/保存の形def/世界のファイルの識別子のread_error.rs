//! 世界のファイルから、アセットの識別子の区画だけを読めない理由。開いたファイルから読む入出力の失敗と、ファイルの形が世界のファイルの保存の形に合わない失敗を分ける。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::先頭データのアセットの識別子Error;

use super::世界のファイルのreadError;

/// 世界のファイルの識別子のreadErrorとは、開いた世界のファイルから、アセットの識別子の区画を読めない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 世界のファイルの識別子のreadError {
    /// 開いたファイルの大きさを調べるか、読み進めるときの入出力の失敗。
    #[error("ファイルを読めない: {説明}")]
    ファイルを読めない {
        /// 入出力の失敗の文。
        説明: String,
    },
    /// ファイルの形が、世界のファイルの保存の形に合わない。
    #[error("{0}")]
    形が合わない(世界のファイルのreadError),
}

impl M不変Data for 世界のファイルの識別子のreadError {}
impl MValueObject for 世界のファイルの識別子のreadError {}

impl 世界のファイルの識別子のreadError {
    pub(super) fn from入出力の失敗(失敗: &std::io::Error) -> Self {
        Self::ファイルを読めない { 説明: 失敗.to_string() }
    }

    // 層3の約束が受け取る、先頭データのアセットの識別子Errorにする。入出力の失敗は読めない理由に、形が合わない失敗は解析できない理由にする。
    pub(crate) fn to先頭データのアセットの識別子error(&self) -> 先頭データのアセットの識別子Error {
        match self {
            Self::ファイルを読めない { 説明 } => 先頭データのアセットの識別子Error::ファイルを読めない { 説明: 説明.clone() },
            Self::形が合わない(理由) => 先頭データのアセットの識別子Error::先頭データを解析できない { 説明: 理由.to_string() },
        }
    }
}
