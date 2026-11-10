//! ランチャーの連絡先を書けなかった理由。

/// ランチャーの連絡先のwriteErrorとは、ランチャーの連絡先のファイルを書けなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum ランチャーの連絡先のwriteError {
    #[error("ランチャーの連絡先のJSONを作れない: {0}")]
    内容を作れない(#[from] serde_json::Error),
    #[error("ランチャーの連絡先のファイルを保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
