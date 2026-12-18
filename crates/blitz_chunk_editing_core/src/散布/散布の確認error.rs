//! @explain @contract 散布のコマンドを今のシーンのファイルへ適用できない理由。最小間隔が正の有限であることは散布の最小間隔の型が守るため、確認するのは範囲の区画割りだけである。

use blitz_design::{MValueObject, M不変Data};

/// @explain 散布の確認Errorとは、散布のコマンドを今のシーンのファイルへ適用できない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 散布の確認Error {
    #[error("コマンドのチャンクの区画割りがシーンのファイルの区画割りと違う")]
    範囲が世界の区画割りと違う,
}

impl M不変Data for 散布の確認Error {}
impl MValueObject for 散布の確認Error {}
