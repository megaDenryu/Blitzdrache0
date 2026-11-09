//! 保存の内容を物語帳として読めない理由。

use blitz_editor_core::{保存の形の版の確認Error, 理由を分類できる読み込みError, 読めなかった理由Kind};

use crate::物語帳の検証Error;

/// 物語帳の読み込みErrorとは、保存の内容を物語帳として読めない理由のことである。RON として読めない・版で断った・検証に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 物語帳の読み込みError {
    /// RON として読めない。UTF-8 でない保存の内容と、物語帳の欄の形に合わない保存の内容を含む。
    #[error("RON として読めない: {0}")]
    RONとして読めない(#[from] ron::error::SpannedError),
    /// 版が、読める範囲の外にある。版は2だけを読む。古すぎる版と新しすぎる版のどちらかは、断る理由が持つ。
    #[error("物語帳の版で断った: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
    /// RON として読めたが、物語帳の不変条件を満たさない。
    #[error("物語帳の検証に落ちた: {0}")]
    検証に落ちた(#[from] 物語帳の検証Error),
}

impl 理由を分類できる読み込みError for 物語帳の読み込みError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::版が読める範囲外(理由) => 読めなかった理由Kind::版で断った(*理由),
            Self::RONとして読めない(_) | Self::検証に落ちた(_) => 読めなかった理由Kind::内容が壊れていた,
        }
    }
}
