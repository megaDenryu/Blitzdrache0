//! 鏡に映す設定の生成Error: 鏡に映す設定として使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 鏡に映す設定の生成Errorとは、渡した軸と鏡の面の位置が鏡に映す設定として使えない理由のことである。
/// 鏡の面の位置は、写した位置が単精度の範囲を超えないために、絶対値を10000メートル以下にする。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 鏡に映す設定の生成Error {
    /// 鏡の面の位置の絶対値が10000メートルを超える。
    #[error("鏡の面の位置は絶対値を10000メートル以下にする(渡した値は{}メートル)", .面の位置.値())]
    面の位置が範囲の外 {
        /// 渡した鏡の面の位置。
        面の位置: メートル,
    },
}

impl M不変Data for 鏡に映す設定の生成Error {}
impl MValueObject for 鏡に映す設定の生成Error {}
