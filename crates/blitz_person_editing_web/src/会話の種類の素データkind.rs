//! 会話の種類の素データKind: 会話の場面が持つ2つの会話のどちらかを、ブラウザが名指す通信の形。

use blitz_person_editing_core::会話の種類Kind;
use serde::Deserialize;

/// 会話の種類の素データKindとは、ブラウザがコマンドで、会話の場面の2つの会話のどちらを指すかを知らせる通信の形のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 会話の種類の素データKind {
    /// 1回目に話しかけたときの会話。
    最初の会話,
    /// もう一度話しかけたときの会話。
    もう一度話すときの会話,
}

impl 会話の種類の素データKind {
    pub(crate) fn into会話の種類Kind(self) -> 会話の種類Kind {
        match self {
            Self::最初の会話 => 会話の種類Kind::最初の会話,
            Self::もう一度話すときの会話 => 会話の種類Kind::もう一度話すときの会話,
        }
    }
}
