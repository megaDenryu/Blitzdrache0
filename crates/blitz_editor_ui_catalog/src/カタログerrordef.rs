//! カタログの失敗: UI のカタログのウインドウを作るか、描くか、イベントループを動かすのに失敗した理由。

/// カタログErrorとは、UI のカタログのウインドウを作れないか、描画に失敗したか、イベントループを動かせなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum カタログError {
    #[error("UIのカタログのウインドウを作れない: {0}")]
    ウインドウを作れない(#[from] blitz_display::アプリのウインドウdef::アプリのウインドウError),
    #[error("UIのカタログの描画に失敗した: {0}")]
    描画に失敗した(#[from] blitz_render::レンダラーError),
    #[error("UIのカタログのイベントループを動かせない: {0}")]
    イベントループを動かせない(#[from] winit::error::EventLoopError),
}
