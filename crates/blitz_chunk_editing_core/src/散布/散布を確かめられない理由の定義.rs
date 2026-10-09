//! 散布のコマンドを今の世界のファイルへ適用できない理由。最小間隔が正の有限であることは散布の最小間隔の型が守るため、確かめるのは範囲の区画割りだけである。

use blitz_design::{MValueObject, M不変Data};

/// 散布を確かめられない理由とは、散布のコマンドを今の世界のファイルへ適用できない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 散布を確かめられない理由 {
    /// コマンドの範囲が、ファイルと別の区画割りの範囲である。
    #[error("コマンドのチャンクの区画割りが世界のファイルの区画割りと違う")]
    範囲が世界の区画割りと違う,
}

impl M不変Data for 散布を確かめられない理由 {}
impl MValueObject for 散布を確かめられない理由 {}
