//! @explain 材質の係数の生成Error: 渡した値が、材質の係数として使えない理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 材質の係数の生成Error {
    /// @contract 値が0以上1以下の有限値でない。
    #[error("材質の係数{値}は使えない(0以上1以下の有限値でなければならない)")]
    値が範囲の外 {
        値: f32,
    },
}

impl M不変Data for 材質の係数の生成Error {}
impl MValueObject for 材質の係数の生成Error {}
