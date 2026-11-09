#[derive(Debug, thiserror::Error)]
pub(crate) enum ランチャーError {
    #[error("ランチャーの保存先を求められない: {0}")]
    保存先を求められない(#[from] blitz_editor_core::ルートの生成Error),
    #[error("ランチャーのウインドウを作れない: {0}")]
    ウインドウを作れない(#[from] blitz_display::アプリのウインドウdef::アプリのウインドウError),
    #[error("ランチャーのフレーム構成を作れない: {0}")]
    フレーム構成を作れない(#[from] blitz_render::フレーム構成の生成Error),
    #[error("ランチャーの描画に失敗した: {0}")]
    描画に失敗した(#[from] blitz_render::レンダラーError),
}
