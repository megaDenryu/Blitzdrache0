//! @explain 目印の識別子を振り直せなかった理由。

use super::目印のreadError;

/// @explain 目印の識別子の振り直しwriteErrorとは、目印の識別子を振り直せなかった理由のことである。目印を読み直せなかったか、書く内容を作れなかったか、書き込めなかったかを分ける。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印の識別子の振り直しwriteError {
    #[error("識別子を振り直す目印を読めない: {0}")]
    目印のreadError(#[from] 目印のreadError),
    #[error("目印のJSONを書けない: {0}")]
    内容を書けない(#[from] serde_json::Error),
    #[error("目印を保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
