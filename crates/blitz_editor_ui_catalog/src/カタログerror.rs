//! @proof カタログの失敗: UI のカタログの起動の引数を読むか、ウインドウを作るか、描くか、イベントループを動かすか、書き出すのに失敗した理由。

/// @proof カタログErrorとは、UI のカタログの起動の引数を読めないか、ウインドウを作れないか、描画に失敗したか、イベントループを動かせなかったか、全部の絵を書き出す前に書き出しが止まった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum カタログError {
    #[error("UIのカタログの起動の引数を読めない: {0}")]
    起動の引数を読めない(#[from] crate::起動の指定def::起動の指定のparseError),
    #[error("UIのカタログのウインドウを作れない: {0}")]
    ウインドウを作れない(#[from] blitz_display::アプリのウインドウdef::アプリのウインドウError),
    #[error("UIのカタログの描画に失敗した: {0}")]
    描画に失敗した(#[from] blitz_render::レンダラーError),
    #[error("UIのカタログのイベントループを動かせない: {0}")]
    イベントループを動かせない(#[from] winit::error::EventLoopError),
    #[error("UIのカタログを書き出せない: {0}")]
    書き出せない(#[from] crate::カタログの書き出しdef::カタログの書き出しError),
}
