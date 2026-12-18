//! @explain 章の表示用の素データ: 物語帳の章1つの通信の形。

use blitz_story_editing_core::章;
use serde::Serialize;

use crate::ブロックの表示用の素データdef::ブロックの表示用の素データ;

/// @explain 章の表示用の素データとは、ブラウザへ送る、章1つの識別子と表題と意図メモと本文(ブロックを並べたもの)のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 章の表示用の素データ {
    識別子: String,
    表題: String,
    意図メモ: String,
    本文: Vec<ブロックの表示用の素データ>,
}

impl 章の表示用の素データ {
    pub(crate) fn from章(章: &章) -> Self {
        Self {
            識別子: 章.識別子().文字列().to_string(),
            表題: 章.表題().文字列().to_string(),
            意図メモ: 章.意図メモ().文字列().to_string(),
            本文: 章.本文().ブロックlist().iter().map(ブロックの表示用の素データ::fromブロック).collect(),
        }
    }
}
