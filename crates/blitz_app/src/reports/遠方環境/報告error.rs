//! @explain 遠方環境報告が起こしうる失敗。GPUの初期化と読み戻し、CPU正本の計算、対照に使う空の描画設定の組み立て、シェーダーの読み込みの4種類に分かれる。

use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum 遠方環境の報告Error {
    #[error("GPUでの遠方環境生成に失敗した: {0}")]
    GPU生成失敗(#[from] blitz_render::レンダラーError),
    #[error("CPU正本の大気計算に失敗した: {0}")]
    CPU計算失敗(#[from] blitz_render::atmosphere::大気数学Error),
    #[error("対照に使う空の描画設定を組めなかった: {0}")]
    対照の空の描画設定の組み立て失敗(#[from] blitz_engine::sky::天空状態の計算Error),
    #[error("埋め込みシェーダーの読み込みに失敗した: {0}")]
    シェーダー読み込み失敗(#[from] blitz_display::埋め込みシェーダーの組み立てdef::埋め込みシェーダーの組み立てError),
}
