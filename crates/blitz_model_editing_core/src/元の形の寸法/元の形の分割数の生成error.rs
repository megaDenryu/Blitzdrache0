//! @explain 元の形の分割数の生成Error: 渡した数が元の形の分割数として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 元の形の分割数の生成Errorとは、渡した数が元の形の分割数として使えない理由のことである。分割数は下限以上64以下である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 元の形の分割数の生成Error {
    /// @contract 数が下限より小さいか、64を超える。
    #[error("分割数は{下限}以上64以下にする(渡した値は{数})")]
    範囲の外 {
        数: u32,
        /// @explain その向きの分割数の下限。
        下限: u8,
    },
}

impl M不変Data for 元の形の分割数の生成Error {}
impl MValueObject for 元の形の分割数の生成Error {}
