//! モデルのコマンドの確認Error: モデルCommandを今のモデルのファイル(形1つとモデル全体の値)へ当てられない理由。形のコマンドの理由と、モデル全体の値のコマンドの理由のどちらかを包む。
//! `モデルのファイル` が `モデルCommand` を確認の入口で形のコマンドとモデル全体の値のコマンドへ振り分けるあいだだけ使う。理由の中身は、包んだ2つの型が持つ。

use blitz_design::{MValueObject, M不変Data};

use super::{モデル全体の値のコマンドの確認Error, 形のコマンドの確認Error};

/// モデルのコマンドの確認Errorとは、モデルCommandを今のモデルのファイルへ当てられない理由のことであり、形のコマンドの確認に落ちた理由か、モデル全体の値のコマンドの確認に落ちた理由のどちらかである。確認に落ちたコマンドはファイルを変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum モデルのコマンドの確認Error {
    /// 形のコマンド(層・箱・スキンウェイト・シェイプキー・UV・材質の層)の確認を通らなかった。
    #[error(transparent)]
    形のコマンドの確認(#[from] 形のコマンドの確認Error),
    /// モデル全体の値のコマンド(骨・画像・材質)の確認を通らなかった。
    #[error(transparent)]
    モデル全体の値のコマンドの確認(#[from] モデル全体の値のコマンドの確認Error),
}

impl M不変Data for モデルのコマンドの確認Error {}
impl MValueObject for モデルのコマンドの確認Error {}
