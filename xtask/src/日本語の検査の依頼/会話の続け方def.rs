//! 会話の続け方: やり直しの呼び出しを、最初の回と同じ会話で続けるか、新しい会話で呼ぶか。最初の回の会話を特定できていれば同じ会話で続け、特定できていなければ新しい会話で呼ぶ。

use std::fmt;

use super::会話のiddef::会話のid;

/// やり直しの呼び出しをどの会話で行うか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 会話の続け方 {
    同じ会話で続ける(会話のid),
    新しい会話で呼ぶ,
}

impl 会話の続け方 {
    /// 最初の回の会話があれば同じ会話で続け、無ければ新しい会話で呼ぶ。
    pub(crate) fn from最初の回の会話(会話: Option<&会話のid>) -> Self {
        会話.map_or(Self::新しい会話で呼ぶ, |会話| Self::同じ会話で続ける(会話.clone()))
    }
}

impl fmt::Display for 会話の続け方 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::同じ会話で続ける(会話) => write!(書き先, "同じ会話 {会話} で"),
            Self::新しい会話で呼ぶ => write!(書き先, "新しい会話(最初の回の会話の ID を特定できなかったため)で"),
        }
    }
}
