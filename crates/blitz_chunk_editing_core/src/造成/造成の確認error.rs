//! @explain 造成Commandを今のシーンのファイルへ適用できない理由。

use crate::押し当ての番号;
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 造成の確認Error {
    /// @contract 押し当ての列の高さの見積もりが安全な範囲に収まらない。
    #[error("{押し当てた場所の番号:?}番目の押し当てで高さが単精度の範囲を超えるおそれがある")]
    押し当てた高さが単精度に収まらないおそれがある {
        /// @explain 押し当ての列の中の番号。
        押し当てた場所の番号: 押し当ての番号,
    },
    /// @contract 押し当てた場所が世界の正方形の外にある。
    #[error("{押し当てた場所の番号}番目の押し当てた場所が世界の外にある")]
    押し当てた場所が世界の外にある {
        /// @explain 外にあった押し当てた場所の、列の中の番号(0から数える)。
        押し当てた場所の番号: usize,
    },
    #[error("コマンドの範囲の区画割りがシーンのファイルの区画割りと違う")]
    範囲が世界の区画割りと違う,
}

impl M不変Data for 造成の確認Error {}
impl MValueObject for 造成の確認Error {}
