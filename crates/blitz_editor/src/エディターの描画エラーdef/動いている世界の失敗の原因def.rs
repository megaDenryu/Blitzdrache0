//! @explain 動いている世界の失敗の原因: 世界が返した失敗を feature に依らず保持する。

use blitz_editor_view::{画面に出す理由, 画面の案内};

/// @explain 動いている世界の失敗の原因とは、世界の進行と描画の準備で返された失敗だけを描画エラーへ運ぶ原因のことである。
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub(crate) struct 動いている世界の失敗の原因(Box<dyn std::error::Error + Send + Sync>);

impl 動いている世界の失敗の原因 {
    /// @explain @contract 世界の失敗として分類した原因を包む。一般の描画エラーへの From は作らない。
    pub(crate) fn from原因(原因: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self(原因)
    }
}

impl 画面に出す理由 for 動いている世界の失敗の原因 {
    fn 画面への案内(&self) -> 画面の案内 {
        画面の案内::from定数("再生中のシーンを進めるか、描く準備をするところで失敗しました。", "ログで詳しい内容を確認してから、もう一度「再生する」を押してください。")
    }
}
