//! @explain 押し出しの設定の生成Error: 渡した距離が、押し出しの設定として使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @explain @contract 押し出しの設定の生成Errorとは、渡した距離が押し出しの設定として使えない理由のことである。距離は0でなく、絶対値が10000メートル以下である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 押し出しの設定の生成Error {
    #[error("押し出しの距離が0である")]
    距離が0である,
    /// @explain 距離の絶対値が10000メートルを超える。
    #[error("押し出しの距離は絶対値を10000メートル以下にする(渡した値は{}メートル)", .距離.値())]
    距離が範囲の外 {
        距離: メートル,
    },
}

impl M不変Data for 押し出しの設定の生成Error {}
impl MValueObject for 押し出しの設定の生成Error {}
