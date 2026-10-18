//! 静的TRSの生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 静的TRSの生成Error {
    #[error("静的TRSの平行移動に非有限の成分がある")]
    平行移動が非有限,
    #[error("静的TRSの回転に非有限の成分がある")]
    回転が非有限,
    #[error("静的TRSのスケールに非有限の成分がある")]
    スケールが非有限,
}
