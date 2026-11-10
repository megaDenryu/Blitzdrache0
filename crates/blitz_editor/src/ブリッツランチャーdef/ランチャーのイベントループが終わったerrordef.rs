//! ランチャーのイベントループへ出来事を送れなかった理由。

/// ランチャーのイベントループが終わったErrorとは、出来事を送る先のイベントループが終わっていて、出来事を送れなかったことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("ランチャーのイベントループが終わっていて、出来事を送れない")]
pub(super) struct ランチャーのイベントループが終わったError;
