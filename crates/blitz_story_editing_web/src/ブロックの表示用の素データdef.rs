//! @explain ブロックの表示用の素データ: 章の本文を構成するブロック1つの通信の形。

use blitz_story_editing_core::ブロック;
use serde::Serialize;

use crate::ブロックの中身の表示用の素データdef::ブロックの中身の表示用の素データ;

/// @explain ブロックの表示用の素データとは、ブラウザへ送る、ブロック1つの識別子と中身のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct ブロックの表示用の素データ {
    識別子: String,
    中身: ブロックの中身の表示用の素データ,
}

impl ブロックの表示用の素データ {
    pub(crate) fn fromブロック(ブロック: &ブロック) -> Self {
        Self {
            識別子: ブロック.識別子().文字列().to_string(),
            中身: ブロックの中身の表示用の素データ::fromブロックの中身(ブロック.中身()),
        }
    }
}
