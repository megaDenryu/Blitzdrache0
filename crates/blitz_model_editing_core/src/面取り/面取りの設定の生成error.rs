//! @explain 面取りの設定の生成Error: 渡した幅と分割数が、面取りの設定として使えない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// @explain @contract 面取りの設定の生成Errorとは、渡した幅と分割数が面取りの設定として使えない理由のことである。幅は0メートルより大きく10000メートル以下であり、分割数は1以上32以下である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 面取りの設定の生成Error {
    /// @contract 幅が0以下か、10000メートルを超える。
    #[error("面取りの幅は0メートルより大きく10000メートル以下にする(渡した値は{}メートル)", .幅.値())]
    幅が範囲の外 {
        幅: メートル,
    },
    #[error("面取りの分割数は1以上32以下にする(渡した値は{分割数})")]
    分割数が範囲の外 {
        分割数: u32,
    },
}

impl M不変Data for 面取りの設定の生成Error {}
impl MValueObject for 面取りの設定の生成Error {}
