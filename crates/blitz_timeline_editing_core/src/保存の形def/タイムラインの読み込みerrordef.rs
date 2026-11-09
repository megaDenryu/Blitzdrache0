//! 保存の内容をタイムラインのファイルとして読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形の版の確認Error, 理由を分類できる読み込みError, 読めなかった理由Kind};

use super::タイムラインの検証errordef::タイムラインの検証Error;

/// タイムラインの読み込みErrorとは、保存の内容をタイムラインのファイルとして読めない理由のことである。JSON として読めない・版で断った・検証に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum タイムラインの読み込みError {
    /// JSON として読めない。UTF-8 でない保存の内容と、保存の形の欄に合わない保存の内容を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 版が、読める範囲の外にある。古すぎる版と新しすぎる版のどちらかは、断る理由が持つ。
    #[error("タイムラインの版で断った: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
    /// JSON として読めたが、タイムラインの不変条件を満たさない。
    #[error("タイムラインの検証に落ちた: {0}")]
    検証に落ちた(#[from] タイムラインの検証Error),
}

impl M不変Data for タイムラインの読み込みError {}
impl MValueObject for タイムラインの読み込みError {}

impl 理由を分類できる読み込みError for タイムラインの読み込みError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::版が読める範囲外(理由) => 読めなかった理由Kind::版で断った(*理由),
            Self::JSONとして読めない { .. } | Self::検証に落ちた(_) => 読めなかった理由Kind::内容が壊れていた,
        }
    }
}
