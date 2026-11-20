//! 面取りの設定の生成Error: 渡した幅が、面取りの設定として使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 面取りの設定の生成Errorとは、渡した幅が面取りの設定として使えない理由のことである。幅は0メートルより大きく10000メートル以下である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 面取りの設定の生成Error {
    /// 幅が0以下か、10000メートルを超える。
    #[error("面取りの幅は0メートルより大きく10000メートル以下にする(渡した値は{}メートル)", .幅.値())]
    幅が範囲の外 {
        /// 渡した幅。
        幅: メートル,
    },
}

impl M不変Data for 面取りの設定の生成Error {}
impl MValueObject for 面取りの設定の生成Error {}
