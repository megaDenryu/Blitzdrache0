//! GPUから読み戻した成分を位置へ変えるときの失敗。

#[derive(Debug, thiserror::Error)]
pub(crate) enum 読み戻した位置の生成Error {
    #[error("GPUから読み戻した位置の成分が有限でない: {0}")]
    非有限(#[from] blitz_math::単位の量の生成Error),
}
