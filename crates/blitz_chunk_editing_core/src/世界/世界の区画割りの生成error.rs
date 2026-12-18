//! @explain 渡した値が世界の区画割りとして使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 世界の区画割りの生成Error {
    #[error("チャンクの1辺の長さ{一辺の長さ:?}が正の有限値でない")]
    一辺の長さが正の有限値でない {
        一辺の長さ: メートル,
    },
    #[error("1軸あたりのチャンク数が0である")]
    チャンク数が0,
    #[error("チャンクあたりの格子解像度{升目の数}が2の冪でない")]
    格子解像度が2の冪でない {
        /// @explain 渡した1辺の升目の数。
        升目の数: u16,
    },
}

impl M不変Data for 世界の区画割りの生成Error {}
impl MValueObject for 世界の区画割りの生成Error {}
