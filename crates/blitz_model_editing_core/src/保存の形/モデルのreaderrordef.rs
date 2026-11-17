//! 保存の内容をモデルのファイルとして読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形の版の確認Error, 読めなかった理由Kind, 読めなかった理由を判定できる};

use super::モデルの値の確認errordef::モデルの値の確認Error;

/// モデルのreadErrorとは、保存の内容をモデルのファイルとして読めない理由のことである。JSON として読めない・版で断った・値の確認に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum モデルのreadError {
    /// JSON として読めない。UTF-8 でない保存の内容と、保存の形の欄に合わない保存の内容を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 保存の形の版が、読める範囲の外にある。古すぎる版と新しすぎる版のどちらかは、断る理由が持つ。
    #[error("モデルの保存の形の版で断った: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
    /// JSON として読めたが、値がモデルのファイルとして使えない。
    #[error("モデルの値の確認に落ちた: {0}")]
    値の確認に落ちた(#[from] モデルの値の確認Error),
}

impl M不変Data for モデルのreadError {}
impl MValueObject for モデルのreadError {}

impl 読めなかった理由を判定できる for モデルのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::版が読める範囲外(理由) => 読めなかった理由Kind::バージョンで断った((*理由).into()),
            Self::JSONとして読めない { .. } | Self::値の確認に落ちた(_) => 読めなかった理由Kind::内容が壊れていた,
        }
    }
}
