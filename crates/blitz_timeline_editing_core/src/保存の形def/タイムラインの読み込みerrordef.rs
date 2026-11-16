//! 保存の内容をタイムラインのファイルとして読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由を判定できる};

use super::タイムラインの検証errordef::タイムラインの検証Error;

/// タイムラインの読み込みErrorとは、保存の内容をタイムラインのファイルとして読めない理由のことである。JSON として読めない・バージョンで断った・検証に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum タイムラインの読み込みError {
    /// JSON として読めない。UTF-8 でない保存の内容と、保存の形の欄に合わない保存の内容を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// バージョンが、読み書きする組と違う。古いバージョンと新しいバージョンのどちらかは、断る理由が持つ。
    #[error("タイムラインのバージョンで断った: {0}")]
    バージョンが違う(#[from] 保存の形のバージョンの確認Error),
    /// JSON として読めたが、タイムラインの不変条件を満たさない。
    #[error("タイムラインの検証に落ちた: {0}")]
    検証に落ちた(#[from] タイムラインの検証Error),
}

impl M不変Data for タイムラインの読み込みError {}
impl MValueObject for タイムラインの読み込みError {}

impl 読めなかった理由を判定できる for タイムラインの読み込みError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョンが違う(理由) => 読めなかった理由Kind::バージョンで断った(*理由),
            Self::JSONとして読めない { .. } | Self::検証に落ちた(_) => 読めなかった理由Kind::内容が壊れていた,
        }
    }
}
