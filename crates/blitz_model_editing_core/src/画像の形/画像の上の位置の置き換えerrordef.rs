//! 画像の上の位置の置き換えError: 渡された成分が、画像の上の位置の横または縦を置き換える値として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 画像の上の位置の置き換えErrorとは、渡された横または縦の成分が有限値でなく、画像の上の位置の横または縦を置き換える値として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 画像の上の位置の置き換えError {
    /// 横の成分が有限値でない。
    #[error("画像の上の位置の横{横}は、有限値でなければならない")]
    横が有限値でない {
        /// 渡された横の成分。
        横: f32,
    },
    /// 縦の成分が有限値でない。
    #[error("画像の上の位置の縦{縦}は、有限値でなければならない")]
    縦が有限値でない {
        /// 渡された縦の成分。
        縦: f32,
    },
}

impl M不変Data for 画像の上の位置の置き換えError {}
impl MValueObject for 画像の上の位置の置き換えError {}
