//! @explain 頂点の接線の生成が返す失敗型。

use blitz_math::方向の生成Error;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 頂点の接線の生成Error {
    #[error("頂点の接線の向きが単位方向でない: {0}")]
    向きが不正(#[from] 方向の生成Error),
    #[error("頂点の接線の w 成分{w}が+1でも-1でもない")]
    掌の向きが不正 { w: f32 },
}
