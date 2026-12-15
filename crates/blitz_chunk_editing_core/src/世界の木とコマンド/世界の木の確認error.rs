//! 世界の木の確認Error: 世界の木Commandを今の世界の木へ適用できない理由。チャンクの部分木の中の理由は、形を持たない木の確認の理由をそのまま持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, 形を持たない木のコマンドの確認Error, 部分木の差し込みError};

use crate::大域の置き方の変換Error;

/// 世界の木の確認Errorとは、世界の木Commandを今の世界の木へ適用できない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 世界の木の確認Error {
    /// 名指したゲームオブジェクトが世界の木に無い。
    #[error("ゲームオブジェクト{}が世界に無い", .0.番号())]
    ゲームオブジェクトが無い(ゲームオブジェクトの識別子),
    /// 発行する識別子が、世界のどこかのチャンクですでに使われている。
    #[error("識別子{}は世界のどこかですでに使われている", .0.番号())]
    識別子がすでに使われている(ゲームオブジェクトの識別子),
    /// 大域の置き方から、入るチャンクとローカル変換を決められない。
    #[error(transparent)]
    置き方を決められない(#[from] 大域の置き方の変換Error),
    /// チャンクの部分木のコマンドの確認に落ちた。
    #[error(transparent)]
    部分木の確認に落ちた(#[from] 形を持たない木のコマンドの確認Error),
    /// チャンクの境を越えて、移った先のチャンクの部分木へ差し込めない。
    #[error("移った先のチャンクへ差し込めない: {0}")]
    移った先へ差し込めない(#[from] 部分木の差し込みError),
}

impl M不変Data for 世界の木の確認Error {}
impl MValueObject for 世界の木の確認Error {}
