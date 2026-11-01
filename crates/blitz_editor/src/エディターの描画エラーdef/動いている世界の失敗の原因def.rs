//! 動いている世界の失敗の原因: 世界が返した失敗を feature に依らず保持する。

/// 動いている世界の失敗の原因とは、世界の進行と描画の準備で返された失敗だけを描画エラーへ運ぶ原因のことである。
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub(crate) struct 動いている世界の失敗の原因(Box<dyn std::error::Error + Send + Sync>);

impl 動いている世界の失敗の原因 {
    /// 世界の失敗として分類した原因を包む。一般の描画エラーへの From は作らない。
    pub(crate) fn from原因(原因: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self(原因)
    }

    /// ゲームの停止を知らせるために、元の原因を借りる。
    pub(crate) fn as_ref(&self) -> &(dyn std::error::Error + Send + Sync) {
        self.0.as_ref()
    }
}
