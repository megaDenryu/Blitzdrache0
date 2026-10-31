//! ビルドの記録の組み立てError: 4つの役割の記載から、ビルドの記録を作れなかった理由。

use std::fmt;

use super::記録するファイルの役割def::記録するファイルの役割Kind;

/// 記載の並びからビルドの記録を作れなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ビルドの記録の組み立てError {
    /// 並びに、この役割の記載が無い。
    役割が欠けた {
        /// 記載が無かった役割。
        役割: 記録するファイルの役割Kind,
    },
    /// 並びに、この役割の記載が2つ以上ある。
    役割が重なった {
        /// 記載が重なった役割。
        役割: 記録するファイルの役割Kind,
    },
}

impl fmt::Display for ビルドの記録の組み立てError {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::役割が欠けた { 役割 } => write!(フォーマッタ, "{役割} の記載が無い"),
            Self::役割が重なった { 役割 } => write!(フォーマッタ, "{役割} の記載が2つ以上ある"),
        }
    }
}

impl std::error::Error for ビルドの記録の組み立てError {}
