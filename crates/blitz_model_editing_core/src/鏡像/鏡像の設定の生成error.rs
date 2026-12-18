//! @proof 鏡像の設定の生成Error: 鏡像の設定Parameterが、鏡像の設定として使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @proof @contract @purpose 鏡像の設定の生成Errorとは、渡した鏡像の設定Parameterが鏡像の設定として使えない理由のことである。
/// 鏡の面の位置は、映した位置が単精度の範囲を超えないために、絶対値を10000メートル以下にする。許容の幅は、鏡の面の位置と同じ理由で、0メートル以上10000メートル以下にする。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 鏡像の設定の生成Error {
    /// @proof 鏡の面の位置の絶対値が10000メートルを超える。
    #[error("鏡の面の位置は絶対値を10000メートル以下にする(渡した値は{}メートル)", .面の位置.値())]
    面の位置が範囲の外 {
        面の位置: メートル,
    },
    /// @proof 許容の幅が0メートル未満か、10000メートルを超える。
    #[error("許容の幅は0メートル以上10000メートル以下にする(渡した値は{}メートル)", .許容の幅.値())]
    許容の幅が範囲の外 {
        許容の幅: メートル,
    },
}

impl M不変Data for 鏡像の設定の生成Error {}
impl MValueObject for 鏡像の設定の生成Error {}
