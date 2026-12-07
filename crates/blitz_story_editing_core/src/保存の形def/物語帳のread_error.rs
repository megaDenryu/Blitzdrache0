//! 保存の内容を物語帳として読めない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{保存の形のバージョンの確認Error, 読めなかった理由Kind, 読めなかった理由の判定};

use crate::物語帳の確認Error;

/// 物語帳のreadErrorとは、保存の内容を物語帳として読めない理由のことである。RON として読めない・バージョン不一致・確認に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 物語帳のreadError {
    /// RON として読めない。UTF-8 でない保存の内容と、物語帳の欄の形に合わない保存の内容を含む。
    #[error("RON として読めない: {0}")]
    RONとして読めない(#[from] ron::error::SpannedError),
    /// 保存の形のバージョンが、読み書きするバージョンと違う。古いバージョンと新しいバージョンのどちらかは、断る理由が持つ。
    #[error("物語帳のバージョン不一致: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
    /// RON として読めたが、物語帳の不変条件を満たさない。
    #[error("物語帳の確認に落ちた: {0}")]
    確認に落ちた(#[from] 物語帳の確認Error),
}

impl M不変Data for 物語帳のreadError {}
impl MValueObject for 物語帳のreadError {}

impl 読めなかった理由の判定 for 物語帳のreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        match self {
            Self::バージョン不一致(理由) => 読めなかった理由Kind::バージョン不一致(*理由),
            Self::RONとして読めない(_) | Self::確認に落ちた(_) => 読めなかった理由Kind::内容破損,
        }
    }
}
