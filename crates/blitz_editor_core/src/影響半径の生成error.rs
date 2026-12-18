//! @explain 影響半径の生成Error: 渡した長さが影響半径として使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 影響半径の生成Error {
    /// @explain 長さが0以下か有限でない。
    #[error("影響半径{長さ:?}が正の有限値でない")]
    正の有限値でない {
        長さ: メートル,
    },
}

impl M不変Data for 影響半径の生成Error {}
impl MValueObject for 影響半径の生成Error {}
