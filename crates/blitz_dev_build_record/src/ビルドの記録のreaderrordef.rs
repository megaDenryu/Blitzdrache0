//! ビルドの記録のreadError: 出力先のビルドの記録のファイルから、ビルドの記録を読めなかった理由。

use std::fmt;

use blitz_file::絶対ファイルパス;

use super::ビルドの記録のparseerrordef::ビルドの記録のparseError;

/// ビルドの記録のファイルを読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ビルドの記録のreadError {
    /// ファイルが無いか、読めなかった。出力先の外のエディターや、`playtest-build` を一度も通していない出力先では、ここで断られる。
    ファイルを読めない {
        /// ビルドの記録のファイル。
        ファイル: 絶対ファイルパス,
        /// 標準ライブラリが返した失敗の説明。
        事由: String,
    },
    /// ファイルは読めたが、中身がビルドの記録の形でない。版が違う場合を含む。
    中身が壊れている {
        /// ビルドの記録のファイル。
        ファイル: 絶対ファイルパス,
        /// 文字の読み取りの失敗の理由。
        理由: ビルドの記録のparseError,
    },
}

impl fmt::Display for ビルドの記録のreadError {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ファイルを読めない { ファイル, 事由 } => write!(フォーマッタ, "ビルドの記録 {ファイル} を読めない: {事由}"),
            Self::中身が壊れている { ファイル, 理由 } => write!(フォーマッタ, "ビルドの記録 {ファイル} の中身が読めない: {理由}"),
        }
    }
}

impl std::error::Error for ビルドの記録のreadError {}
