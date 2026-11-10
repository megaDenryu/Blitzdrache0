//! 目印の入出力の失敗を、無い・壊れている・版が読めない、識別子を書き足せないに分ける型。

use super::プロジェクトの名前の生成Error;
use blitz_editor_core::{保存の形の版の確認Error, プロジェクトの識別子の生成Error};

/// 目印のreadErrorとは、プロジェクトの目印を読めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印のreadError {
    #[error("プロジェクト.blitzproject が無い")]
    目印が無い,
    #[error("プロジェクト.blitzproject を読めない: {0}")]
    ファイルを読めない(std::io::Error),
    #[error("プロジェクト.blitzproject の内容が壊れている: {0}")]
    内容が壊れている(#[from] serde_json::Error),
    #[error("プロジェクト.blitzproject の名前が使えない: {0}")]
    名前が使えない(#[from] プロジェクトの名前の生成Error),
    #[error("プロジェクト.blitzproject の識別子が使えない: {0}")]
    識別子が使えない(#[from] プロジェクトの識別子の生成Error),
    #[error("プロジェクト.blitzproject の版を読めない: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
}

/// 目印のwriteErrorとは、目印を新しく保存できなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印のwriteError {
    #[error(transparent)]
    名前が使えない(#[from] プロジェクトの名前の生成Error),
    #[error("目印のJSONを書けない: {0}")]
    内容を書けない(#[from] serde_json::Error),
    #[error("目印を保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}

/// 目印の識別子のwriteErrorとは、版1の目印へ識別子を書き足せなかったか、版2の目印の識別子を振り直せなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印の識別子のwriteError {
    #[error("識別子を書き足す目印を読めない: {0}")]
    読めない(#[from] 目印のreadError),
    #[error("プロジェクト.blitzproject は識別子を既に持つため、書き足さない")]
    識別子が既にある,
    #[error("プロジェクト.blitzproject は識別子をまだ持たないため、振り直さない")]
    識別子がまだ無い,
    #[error("目印のJSONを書けない: {0}")]
    内容を書けない(#[from] serde_json::Error),
    #[error("目印を保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
