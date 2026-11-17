//! 仕様データのreadError: 保存の内容か通信の値を、仕様データとして読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由を判定できる};

/// 仕様データのreadErrorとは、保存の内容か通信の値を仕様データとして読めない理由のことである。形の検証だけを行い、形のほかの不変条件は見ない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 仕様データのreadError {
    /// JSON として読めない。空の内容もここに入る。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// JSON としては読めたが、仕様シートの配列の形(欄の有無と種類)に合わない。
    #[error("仕様シートの配列の形に合わない: {説明}")]
    形に合わない {
        /// 合わなかった理由の文。
        説明: String,
    },
    /// バージョンの欄を持つオブジェクトのバージョンが、読み書きするバージョンと違う。古いバージョンと新しいバージョンのどちらかは、断る理由が持つ。
    #[error("仕様データのバージョン不一致: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
}

impl M不変Data for 仕様データのreadError {}
impl MValueObject for 仕様データのreadError {}

impl 読めなかった理由を判定できる for 仕様データのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::JSONとして読めない { .. } | Self::形に合わない { .. } => 読めなかった理由Kind::内容破損,
        }
    }
}
