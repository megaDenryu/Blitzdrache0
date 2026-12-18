//! @explain @contract 世界のファイルのコマンドを今のファイルへ適用できない理由。選択肢は世界のファイルのコマンドと1対1に対応する。

use blitz_design::{MValueObject, M不変Data};

use crate::地表材質::材質のコマンドの確認Error;
use crate::見下ろし図::見下ろし図のコマンドの確認Error;
use crate::造成の確認Error;
use crate::道路::道路のコマンドの確認Error;
use crate::{世界の木の確認Error, 動物の確認Error, 建物の確認Error, 散布の確認Error};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 世界のファイルのコマンドの確認Error {
    #[error(transparent)]
    造成(#[from] 造成の確認Error),
    #[error(transparent)]
    材質(#[from] 材質のコマンドの確認Error),
    #[error(transparent)]
    建物(#[from] 建物の確認Error),
    #[error(transparent)]
    散布(#[from] 散布の確認Error),
    #[error(transparent)]
    道路(#[from] 道路のコマンドの確認Error),
    #[error(transparent)]
    見下ろし図(#[from] 見下ろし図のコマンドの確認Error),
    #[error(transparent)]
    動物(#[from] 動物の確認Error),
    #[error(transparent)]
    世界の木(#[from] 世界の木の確認Error),
}

impl M不変Data for 世界のファイルのコマンドの確認Error {}
impl MValueObject for 世界のファイルのコマンドの確認Error {}
