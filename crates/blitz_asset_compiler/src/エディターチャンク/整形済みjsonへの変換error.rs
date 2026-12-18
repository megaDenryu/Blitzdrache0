//! @explain 整形済みJSONへの変換Error: 書き出す形式版4のチャンクを、整形済みのJSONにできなかった理由。

/// @explain 整形済みJSONへの変換Errorとは、書き出す形式版4のチャンクを、整形済みのJSONのバイト列にできなかった理由のことである。
/// 原因の `serde_json::Error` は中に持ち、公開の署名には出さない。
#[derive(Debug, thiserror::Error)]
#[error("チャンクのJSONを整形済みの形にできなかった: {原因}")]
pub struct 整形済みJSONへの変換Error {
    原因: serde_json::Error,
}

impl 整形済みJSONへの変換Error {
    pub(super) fn from原因(原因: serde_json::Error) -> Self {
        Self { 原因 }
    }
}
