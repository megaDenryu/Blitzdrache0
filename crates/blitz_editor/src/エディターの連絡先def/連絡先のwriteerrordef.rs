//! エディターの連絡先を書けなかった理由。

/// 連絡先のwriteErrorとは、エディターの連絡先のファイルを書けなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 連絡先のwriteError {
    #[error("連絡先のJSONを作れない: {0}")]
    内容を作れない(#[from] serde_json::Error),
    #[error("連絡先のファイルを保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
