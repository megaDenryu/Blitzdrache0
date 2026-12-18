//! @explain ランチャーのイベントループへ出来事を送れなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// @explain ランチャーのイベントループへの出来事の送信Errorとは、出来事を送る先のイベントループが終わっていて、出来事を送れなかったことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("ランチャーのイベントループが終わっていて、出来事を送れない")]
pub(super) struct ランチャーのイベントループへの出来事の送信Error;

impl M不変Data for ランチャーのイベントループへの出来事の送信Error {}
impl MValueObject for ランチャーのイベントループへの出来事の送信Error {}
