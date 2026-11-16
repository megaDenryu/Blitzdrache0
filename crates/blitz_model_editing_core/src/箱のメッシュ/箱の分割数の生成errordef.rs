//! 箱の分割数の生成Error: 渡した数が箱の分割数として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 箱の分割数の生成Errorとは、渡した数が箱の分割数として使えない理由のことである。分割数は1以上64以下である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 箱の分割数の生成Error {
    /// 数が0か、64を超える。
    #[error("箱の分割数は1以上64以下にする(渡した値は{数})")]
    範囲の外 {
        /// 渡した数。
        数: u32,
    },
}

impl M不変Data for 箱の分割数の生成Error {}
impl MValueObject for 箱の分割数の生成Error {}
