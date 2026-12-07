//! 塗る割合の生成Error: 渡された割合が、塗る割合として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 塗る割合の生成Errorとは、渡された割合が、塗る割合として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 塗る割合の生成Error {
    /// 渡された割合が0以上1以下でない(非数を含む)。
    #[error("塗る割合{割合}は、0以上1以下でなければならない")]
    範囲の外 {
        /// 渡された割合。
        割合: f64,
    },
}

impl M不変Data for 塗る割合の生成Error {}
impl MValueObject for 塗る割合の生成Error {}
