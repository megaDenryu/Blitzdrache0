//! 塗る出来事の位置の置き換えError: 塗る出来事の位置の横か縦を置き換えられなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// 塗る出来事の位置の置き換えErrorとは、塗る出来事の位置の横か縦へ渡した値が有限値でなかったために置き換えられなかった理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 塗る出来事の位置の置き換えError {
    /// 横が有限値でない。持つ値は渡した横である。
    #[error("塗る出来事の位置の横 {横} が有限値でない")]
    横が有限値でない {
        /// 渡した横。
        横: f32,
    },
    /// 縦が有限値でない。持つ値は渡した縦である。
    #[error("塗る出来事の位置の縦 {縦} が有限値でない")]
    縦が有限値でない {
        /// 渡した縦。
        縦: f32,
    },
}

impl M不変Data for 塗る出来事の位置の置き換えError {}
impl MValueObject for 塗る出来事の位置の置き換えError {}
