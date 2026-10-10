//! 派生表現報告が起こしうる失敗。GPUの初期化と読み戻し、CPU正本の畳み込みの入力、シェーダーの読み込みの3種類に分かれる。

use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum 派生表現の報告Error {
    #[error("GPUでの派生表現の生成に失敗した: {0}")]
    GPU生成失敗(#[from] blitz_render::レンダラーError),
    #[error("CPU正本の派生表現の計算に失敗した: {0}")]
    CPU計算失敗(#[from] blitz_render::distant_environment::derived::派生表現Error),
    #[error("埋め込みシェーダーの読み込みに失敗した: {0}")]
    シェーダー読み込み失敗(#[from] blitz_display::埋め込みシェーダーの組み立ての定義::埋め込みシェーダーの組み立てError),
}
