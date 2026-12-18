//! 経路の切り抜きError。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract @see 経路の切り抜きErrorとは、今の経路で切り抜けない理由のことである。切り抜く形は凸に限る(判断8)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 経路の切り抜きError {
    /// @contract 区間を持つ部分経路が1つでない。
    #[error("切り抜く経路の部分経路が{部分経路の数}つあり、1つでない")]
    部分経路が1つでない {
        /// @explain 区間を持つ部分経路の数。
        部分経路の数: usize,
    },
    /// @contract 全周でない楕円の弧か、ほかの区間と組んだ弧を含む。
    #[error("切り抜く経路が、全周の楕円の弧1つだけでない弧を含む")]
    全周でない弧を含む,
    /// @contract 始点・制御点・終点を順につないだ多角形が凸でない。
    #[error("切り抜く経路の、始点・制御点・終点を順につないだ多角形が凸でない")]
    凸でない,
}

impl M不変Data for 経路の切り抜きError {}
impl MValueObject for 経路の切り抜きError {}
