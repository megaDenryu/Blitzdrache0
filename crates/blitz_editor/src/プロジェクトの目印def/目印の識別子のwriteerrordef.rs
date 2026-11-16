//! 目印の識別子を書き換えるときの失敗。

use super::目印のreadError;

/// 目印の識別子のwriteErrorとは、目印の識別子を書き換える操作が共通に持つ、目印を読み直せなかったか、書き込めなかった理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 目印の識別子のwriteError {
    #[error("識別子を書き換える目印を読めない: {0}")]
    読めない(#[from] 目印のreadError),
    #[error("目印のJSONを書けない: {0}")]
    内容を書けない(#[from] serde_json::Error),
    #[error("目印を保存できない: {0}")]
    ファイルを書けない(#[from] std::io::Error),
}
