//! 保存の内容をモデルのファイルとして読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{容れ物のreadError, 読めなかった理由Kind, 読めなかった理由の判定};

use super::モデルの値の確認errordef::モデルの値の確認Error;

/// モデルのreadErrorとは、保存の内容をモデルのファイルとして読めない理由のことである。JSON として読めない・容れ物として読めない・値の確認に落ちたの3つに分かれる。バージョン不一致は、`容れ物として読めない` が持つ `容れ物のreadError` で表す。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum モデルのreadError {
    /// 頭か形の塊が JSON として読めない。UTF-8 でないバイト列と、保存の形が定める項目に合わないバイト列を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 保存の内容のバイト列から、頭と塊の列を読めない。保存の形のバージョンが読み書きするバージョンと違うことと、先頭が `{` で始まる旧形式であることを含む。
    #[error("モデルのファイルを容れ物として読めない: {0}")]
    容れ物として読めない(#[from] 容れ物のreadError),
    /// 頭と塊の列を読めたが、値がモデルのファイルとして使えない。
    #[error("モデルの値の確認に落ちた: {0}")]
    値の確認に落ちた(#[from] モデルの値の確認Error),
}

impl M不変Data for モデルのreadError {}
impl MValueObject for モデルのreadError {}

impl From<serde_json::Error> for モデルのreadError {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}

impl 読めなかった理由の判定 for モデルのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::容れ物として読めない(理由) => 理由.to読めなかった理由kind(),
            Self::JSONとして読めない { .. } | Self::値の確認に落ちた(_) => 読めなかった理由Kind::内容破損,
        }
    }
}
