//! 進行の定義を読めない: 進行の定義のファイルを読めなかった失敗。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_file::絶対ファイルパス;

use crate::進行の定義のファイルのreadError;

/// 進行の定義を読めないとは、進行の定義のファイルを読んで進行の定義にできなかった失敗のことである。ファイルを読めない(入出力の失敗)か、中身が正しくないかの2つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 進行の定義を読めない {
    /// ファイルを読めなかった(入出力の失敗)。
    ファイルを読めない {
        /// 読めなかったファイル。
        ファイル: 絶対ファイルパス,
        /// 入出力の失敗の文。
        説明: String,
    },
    /// ファイルの中身を進行の定義として読めなかった。
    中身が正しくない {
        /// 読めなかったファイル。
        ファイル: 絶対ファイルパス,
        /// 読めなかった理由。
        理由: 進行の定義のファイルのreadError,
    },
}

impl M不変Data for 進行の定義を読めない {}
impl MValueObject for 進行の定義を読めない {}

impl fmt::Display for 進行の定義を読めない {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ファイルを読めない { ファイル, 説明 } => write!(書き先, "進行の定義のファイル {ファイル} を読めない: {説明}"),
            Self::中身が正しくない { ファイル, 理由 } => write!(書き先, "進行の定義のファイル {ファイル} の中身が正しくない: {理由}"),
        }
    }
}

impl std::error::Error for 進行の定義を読めない {}
