//! プレハブのコマンドの確認Error: プレハブCommandを今のプレハブへ当てられない理由。形のコマンドの理由は、形の識別子を添えて持つ(層の識別子は形ごとに発行するので、形をまたぐと重なるため)。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{モデル全体の値のコマンドの確認Error, 形のコマンドの確認Error, 形の識別子};

use crate::{木のコマンドの確認Error, 部分木の持ち込みの確認Error};

/// プレハブのコマンドの確認Errorとは、プレハブCommandを今のプレハブへ当てられない理由のことである。確認を通らなかったコマンドはプレハブを変えない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum プレハブのコマンドの確認Error {
    /// 木のコマンドの確認を通らなかった。
    #[error(transparent)]
    木のコマンドの確認(#[from] 木のコマンドの確認Error),
    /// 形のコマンドが名指した形が形Mapに無い。
    #[error("形{}が無い", .形.番号())]
    形が無い {
        /// 名指した形。
        形: 形の識別子,
    },
    /// 形のコマンドの確認を通らなかった。
    #[error("形{}: {理由}", .形.番号())]
    形のコマンドの確認 {
        /// 当てようとした形。
        形: 形の識別子,
        /// 断った理由。
        理由: 形のコマンドの確認Error,
    },
    /// ファイル全体の値のコマンドの確認を通らなかった。
    #[error(transparent)]
    モデル全体の値のコマンドの確認(#[from] モデル全体の値のコマンドの確認Error),
    /// 部分木を持ち込むコマンドの値が、ノードの並び順か新しい形の指され方の決まりを破っている。
    #[error(transparent)]
    部分木の持ち込みの確認(#[from] 部分木の持ち込みの確認Error),
}

impl M不変Data for プレハブのコマンドの確認Error {}
impl MValueObject for プレハブのコマンドの確認Error {}
