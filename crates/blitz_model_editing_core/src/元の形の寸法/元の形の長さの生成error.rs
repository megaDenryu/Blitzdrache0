//! @explain 元の形の長さの生成Error: 渡した長さが元の形の長さとして使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @proof @contract 元の形の長さの生成Errorとは、渡した長さが元の形の長さとして使えない理由のことである。長さは0メートルより大きく10000メートル以下である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 元の形の長さの生成Error {
    /// @contract 長さが0以下か、10000メートルを超える。
    #[error("長さは0メートルより大きく10000メートル以下にする(渡した値は{}メートル)", .長さ.値())]
    範囲の外 {
        長さ: メートル,
    },
}

impl M不変Data for 元の形の長さの生成Error {}
impl MValueObject for 元の形の長さの生成Error {}
