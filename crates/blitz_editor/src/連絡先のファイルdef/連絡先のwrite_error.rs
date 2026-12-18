//! @explain 連絡先を書けなかった理由。エディターの連絡先とランチャーの連絡先が共有する。

/// @explain @purpose 連絡先のwriteErrorとは、連絡先のファイルを書けなかった理由のことである。エディターの連絡先とランチャーの連絡先は、書く内容が違っても、書けない理由の選択肢が同じであるため、1つの型を共有する。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 連絡先のwriteError {
    #[error("連絡先のJSONを作れない: {0}")]
    内容を作れない(#[from] serde_json::Error),
    #[error("連絡先のファイルを保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
