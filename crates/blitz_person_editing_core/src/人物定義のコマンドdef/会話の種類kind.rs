//! @explain 会話の種類Kind: 会話の場面が持つ2つの会話のどちらか。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// @explain 会話の種類Kindとは、会話の場面が持つ2つの会話のどちらを指すかを表す種類のことである。話しかけた1回目の会話と、もう一度話しかけたときの会話の2つがある。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 会話の種類Kind {
    /// @explain 1回目に話しかけたときの会話。場面の `会話` である。
    最初の会話,
    /// @explain もう一度話しかけたときの会話。場面の `2回目の会話` である。
    もう一度話すときの会話,
}

impl M不変Data for 会話の種類Kind {}
impl MValueObject for 会話の種類Kind {}

impl fmt::Display for 会話の種類Kind {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::最初の会話 => 書き先.write_str("会話"),
            Self::もう一度話すときの会話 => 書き先.write_str("2回目の会話"),
        }
    }
}
