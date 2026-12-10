//! 新しいプロジェクトを書けなかった理由。

use super::雛形のwrite_error::雛形のwriteError;
use crate::プロジェクトの目印def::目印のwriteError;

/// 新しいプロジェクトのwriteErrorとは、新しいプロジェクトの雛形か目印を書けなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 新しいプロジェクトのwriteError {
    #[error("素材フォルダーと .gitattributes と .gitignore を書けない: {0}")]
    雛形を書けない(#[from] 雛形のwriteError),
    #[error("プロジェクトの目印を作れない: {0}")]
    目印を作れない(#[from] 目印のwriteError),
}
