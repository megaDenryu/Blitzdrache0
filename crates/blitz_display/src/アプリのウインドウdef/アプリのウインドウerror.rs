use thiserror::Error;

use super::ui描画::UIテクスチャの更新の生成Error;

/// アプリのウインドウの生成とUI描画で起こる失敗。
#[derive(Debug, Error)]
pub enum アプリのウインドウError {
    /// OSがウィンドウを作れなかった。
    #[error("ウィンドウの生成に失敗した: {0}")]
    ウインドウ生成失敗(#[from] winit::error::OsError),
    /// レンダラーが生成またはUIテクスチャの反映に失敗した。
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーError),
    /// 埋め込みシェーダーを組み立てられなかった。
    #[error(transparent)]
    埋め込みシェーダーの組み立て失敗(#[from] crate::埋め込みシェーダーの組み立てdef::埋め込みシェーダーの組み立てError),
    /// eguiのテクスチャの差分から、UIテクスチャの更新を作れなかった。
    #[error("UIテクスチャの更新の生成に失敗した: {0}")]
    UIテクスチャの更新の生成失敗(#[from] UIテクスチャの更新の生成Error),
}
