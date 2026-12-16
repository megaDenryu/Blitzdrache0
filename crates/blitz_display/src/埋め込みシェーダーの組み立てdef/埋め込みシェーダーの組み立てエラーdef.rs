use thiserror::Error;

#[derive(Debug, Error)]
pub enum 埋め込みシェーダーの組み立てError {
    #[error("シェーダー一式の生成に失敗した: {0}")]
    シェーダー一式不正(#[from] blitz_render::シェーダーError),
    #[error("粒子シェーダー一式の生成に失敗した: {0}")]
    粒子シェーダー一式不正(#[from] blitz_render::粒子シェーダーError),
}
