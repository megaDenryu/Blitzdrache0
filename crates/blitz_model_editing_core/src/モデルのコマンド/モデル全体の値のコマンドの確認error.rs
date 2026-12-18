//! @explain モデル全体の値のコマンドの確認Error: モデル全体の値Commandを、今のモデル全体の値と形の表へ当てられない理由。画像・材質の理由を、種類ごとの型で受ける。

use blitz_design::{MValueObject, M不変Data};

use super::{モデルの材質のコマンドの確認Error, モデルの画像のコマンドの確認Error};

/// @explain @contract モデル全体の値のコマンドの確認Errorとは、モデル全体の値Commandを、今のモデル全体の値と形の表へ当てられない理由のことである。確認に落ちたコマンドは、モデル全体の値もどの形も変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum モデル全体の値のコマンドの確認Error {
    #[error(transparent)]
    画像のコマンドの確認(#[from] モデルの画像のコマンドの確認Error),
    #[error(transparent)]
    材質のコマンドの確認(#[from] モデルの材質のコマンドの確認Error),
}

impl M不変Data for モデル全体の値のコマンドの確認Error {}
impl MValueObject for モデル全体の値のコマンドの確認Error {}
