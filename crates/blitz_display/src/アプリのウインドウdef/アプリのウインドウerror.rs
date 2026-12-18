use thiserror::Error;

use super::ui描画::UIテクスチャの更新の生成Error;

#[derive(Debug, Error)]
pub enum アプリのウインドウError {
    #[error("ウインドウの生成に失敗した: {0}")]
    ウインドウ生成失敗(#[from] winit::error::OsError),
    /// @explain レンダラーが生成またはUIテクスチャの反映に失敗した。
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーError),
    #[error(transparent)]
    埋め込みシェーダーの組み立て失敗(#[from] crate::埋め込みシェーダーの組み立てdef::埋め込みシェーダーの組み立てError),
    /// @explain eguiのテクスチャの差分から、UIテクスチャの更新を作れなかった。
    #[error("UIテクスチャの更新の生成に失敗した: {0}")]
    UIテクスチャの更新の生成失敗(#[from] UIテクスチャの更新の生成Error),
}
