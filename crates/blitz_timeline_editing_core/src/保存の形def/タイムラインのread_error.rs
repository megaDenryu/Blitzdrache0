//! 保存の内容をタイムラインのファイルとして読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由の判定};
use blitz_form_version_json::JSONのparseError;

use super::タイムラインの確認error::タイムラインの確認Error;

/// タイムラインのreadErrorとは、保存の内容をタイムラインのファイルとして読めない理由のことである。JSON として読めない・バージョン不一致・確認に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum タイムラインのreadError {
    /// JSON として読めない。UTF-8 でない内容と、保存の形の欄に合わない内容を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 保存の形のバージョンが、読み書きするバージョンと違う。古いバージョンと新しいバージョンのどちらであるかは、内側の `保存の形のバージョンの確認Error` が持つ。
    #[error("タイムラインのバージョン不一致: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
    /// JSON として読めたが、タイムラインの不変条件を満たさない。
    #[error("タイムラインの確認に落ちた: {0}")]
    確認に落ちた(#[from] タイムラインの確認Error),
}

impl M不変Data for タイムラインのreadError {}
impl MValueObject for タイムラインのreadError {}

impl From<serde_json::Error> for タイムラインのreadError {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl From<JSONのparseError> for タイムラインのreadError {
    fn from(理由: JSONのparseError) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl 読めなかった理由の判定 for タイムラインのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::JSONとして読めない { .. } | Self::確認に落ちた(_) => 読めなかった理由Kind::内容破損,
        }
    }
}
