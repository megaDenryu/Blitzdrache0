//! @explain 登場人物の表示用の素データ: 物語帳の登場人物1人の通信の形。

use blitz_story_editing_core::登場人物;
use serde::Serialize;

/// @explain 登場人物の表示用の素データとは、ブラウザへ送る、登場人物1人の識別子と名前のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 登場人物の表示用の素データ {
    識別子: String,
    名前: String,
}

impl 登場人物の表示用の素データ {
    pub(crate) fn from登場人物(登場人物: &登場人物) -> Self {
        Self {
            識別子: 登場人物.識別子().文字列().to_string(),
            名前: 登場人物.名前().文字列().to_string(),
        }
    }
}
