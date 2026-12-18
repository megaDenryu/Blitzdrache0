//! @explain チャンクストリーミングの指定の引数の解析で返す型付きエラー。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ストリーミングの指定の解析Error {
    #[error("ストリーミング上限の引数が不正だった: {0}")]
    ストリーミング上限不正(String),
    #[error("--streaming-preload-radius引数が不正だった: {0}")]
    先読み半径不正(String),
    #[error("固定経路の引数が不正だった: {0}")]
    固定経路不正(String),
    #[error("チャンク読込設定の引数が不正だった: {0}")]
    チャンク読込設定不正(String),
    #[error("--lod-crack-pair引数が不正だった: {0}")]
    詳細段継ぎ目検査不正(String),
}
