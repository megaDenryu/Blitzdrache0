//! @explain 画像を塗る位置の置き換えError: 画像を塗る位置の横か縦を置き換えられなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// @explain 画像を塗る位置の置き換えErrorとは、画像を塗る位置の横か縦へ渡した値が有限値でなかったために置き換えられなかった理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 画像を塗る位置の置き換えError {
    #[error("画像を塗る位置の横 {横} が有限値でない")]
    横が有限値でない {
        横: f32,
    },
    #[error("画像を塗る位置の縦 {縦} が有限値でない")]
    縦が有限値でない {
        縦: f32,
    },
}

impl M不変Data for 画像を塗る位置の置き換えError {}
impl MValueObject for 画像を塗る位置の置き換えError {}
