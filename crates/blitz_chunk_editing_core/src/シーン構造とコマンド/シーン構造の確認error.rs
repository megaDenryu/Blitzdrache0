//! @explain シーン構造の確認Error: シーン構造Commandを今のシーン構造へ適用できない理由。チャンクの部分木の中の理由は、形を持たない木の確認の理由をそのまま持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, 形を持たない木のコマンドの確認Error, 部分木の差し込みError};

use crate::大域の置き方の変換Error;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum シーン構造の確認Error {
    #[error("ゲームオブジェクト{}が世界に無い", .0.番号())]
    ゲームオブジェクトが無い(ゲームオブジェクトの識別子),
    #[error("識別子{}は世界のどこかですでに使われている", .0.番号())]
    識別子がすでに使われている(ゲームオブジェクトの識別子),
    #[error(transparent)]
    置き方を決められない(#[from] 大域の置き方の変換Error),
    #[error(transparent)]
    部分木の確認に落ちた(#[from] 形を持たない木のコマンドの確認Error),
    #[error("移った先のチャンクへ差し込めない: {0}")]
    移った先へ差し込めない(#[from] 部分木の差し込みError),
}

impl M不変Data for シーン構造の確認Error {}
impl MValueObject for シーン構造の確認Error {}
