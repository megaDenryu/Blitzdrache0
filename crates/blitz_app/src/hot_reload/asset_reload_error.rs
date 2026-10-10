//! 公開済みの実行時アセット一式を読み直す境界で起こる失敗。

#[derive(Debug, thiserror::Error)]
pub(crate) enum 実行時アセット一式の再読込エラー {
    #[error("実行時カタログを読み直せなかった: {0}")]
    カタログ(#[from] blitz_engine::実行時カタログの読み込みError),
    #[error("実行時チャンク目録を読み直せなかった: {0}")]
    チャンク目録(#[from] blitz_engine::実行時チャンク目録の読み込みError),
    #[error("起動時シーンを読み直せなかった: {0}")]
    起動時シーン(#[from] blitz_engine::実行時シーンの読み込みError),
    #[error("地表層テクスチャ集を読み直せなかった: {0}")]
    地表層テクスチャ集(#[from] blitz_engine::surface_layer_textures::地表層テクスチャ集の読み込みError),
}
