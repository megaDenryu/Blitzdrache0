//! @explain @contract シーンのファイルのコマンドを今のファイルへ適用できない理由。選択肢はシーンのファイルのコマンドと1対1に対応する。

use blitz_design::{MValueObject, M不変Data};

use crate::地表材質::材質のコマンドの確認Error;
use crate::見下ろし図::見下ろし図のコマンドの確認Error;
use crate::造成の確認Error;
use crate::{シーン構造の確認Error, 散布の確認Error};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum シーンのファイルのコマンドの確認Error {
    #[error(transparent)]
    造成(#[from] 造成の確認Error),
    #[error(transparent)]
    材質(#[from] 材質のコマンドの確認Error),
    #[error(transparent)]
    散布(#[from] 散布の確認Error),
    #[error(transparent)]
    見下ろし図(#[from] 見下ろし図のコマンドの確認Error),
    #[error(transparent)]
    シーン構造(#[from] シーン構造の確認Error),
}

impl M不変Data for シーンのファイルのコマンドの確認Error {}
impl MValueObject for シーンのファイルのコマンドの確認Error {}
