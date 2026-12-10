//! 人物の見出しの素データ: 人物定義の見出しの通信の形。

use blitz_person_editing_core::人物の見出し;
use serde::Serialize;

/// 人物の見出しの素データとは、ブラウザへ送る、人物のキャラのIDと名前と作者(書いていなければ null)のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 人物の見出しの素データ {
    識別子: String,
    名前: String,
    作者: Option<String>,
}

impl 人物の見出しの素データ {
    pub(crate) fn from見出し(見出し: &人物の見出し) -> Self {
        Self {
            識別子: 見出し.識別子().文字列().to_string(),
            名前: 見出し.名前().文字列().to_string(),
            作者: 見出し.作者().map(|作者| 作者.文字列().to_string()),
        }
    }
}
