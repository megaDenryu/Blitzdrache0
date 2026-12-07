//! モデル全体の値のコマンドの確認Error: モデル全体の値Commandを、今のモデル全体の値と形の表へ当てられない理由。骨・画像・材質の理由を、種類ごとの型で受ける。

use blitz_design::{MValueObject, M不変Data};

use super::{モデルの材質のコマンドの確認Error, モデルの画像のコマンドの確認Error, モデルの骨格のコマンドの確認Error};

/// モデル全体の値のコマンドの確認Errorとは、モデル全体の値Commandを、今のモデル全体の値と形の表へ当てられない理由のことである。確認に落ちたコマンドは、モデル全体の値もどの形も変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum モデル全体の値のコマンドの確認Error {
    /// 骨のコマンドの確認を通らなかった。
    #[error(transparent)]
    モデルの骨格のコマンドの確認(#[from] モデルの骨格のコマンドの確認Error),
    /// 名前付きの画像Mapを変えるコマンドの確認を通らなかった。
    #[error(transparent)]
    画像のコマンドの確認(#[from] モデルの画像のコマンドの確認Error),
    /// 材質Mapを変えるコマンドの確認を通らなかった。
    #[error(transparent)]
    材質のコマンドの確認(#[from] モデルの材質のコマンドの確認Error),
}

impl M不変Data for モデル全体の値のコマンドの確認Error {}
impl MValueObject for モデル全体の値のコマンドの確認Error {}
