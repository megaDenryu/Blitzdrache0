//! 形の塊とモデルの骨格の塊を読めない理由。プレハブが塊を読むときに、プレハブの読めない理由へ包んで返す。

use blitz_design::{MValueObject, M不変Data};

use super::モデルの値の確認errordef::モデルの値の確認Error;

/// モデルのreadErrorとは、形の塊かモデルの骨格の塊を読めない理由のことである。JSON として読めない・値の確認に落ちたの2つに分かれる。容れ物として読めないことは、塊を取り出す側(プレハブ)の読めない理由で表す。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum モデルのreadError {
    /// 先頭データか形の塊が JSON として読めない。UTF-8 でないバイト列と、保存の形が定める項目に合わないバイト列を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 塊を JSON として読めたが、値が形かモデルの骨格として使えない。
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
