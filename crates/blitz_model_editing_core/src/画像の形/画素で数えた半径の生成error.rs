//! 画素で数えた半径の生成Error: 渡された画素の数が、画素で数えた半径として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 画素で数えた半径の生成Errorとは、渡された画素の数が、画像のブラシの半径として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 画素で数えた半径の生成Error {
    /// 画素の数が0以下であるか、有限値でない。
    #[error("ブラシの半径{画素の数}画素は、正の有限値でなければならない")]
    正の有限値でない {
        /// 渡された画素の数。
        画素の数: f32,
    },
}

impl M不変Data for 画素で数えた半径の生成Error {}
impl MValueObject for 画素で数えた半径の生成Error {}
