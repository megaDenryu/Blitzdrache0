//! @explain 進行の定義の状態の素データ: 進行の定義のファイルが無いか、読めたか、読めなかったかの通信の形。

use blitz_person_editing_core::進行の定義の読み込みの状態;
use serde::Serialize;

/// @explain @contract 進行の定義の状態の素データとは、ブラウザへ送る、進行の定義のファイルが無い・読めた・読めなかった(理由の文つき)のどれかのことである。欄 `種類` がどれかを表す。無いときと読めなかったときは、章と時間帯の表を出せない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum 進行の定義の状態の素データ {
    無い,
    読めた,
    読めない {
        理由: String,
    },
}

impl 進行の定義の状態の素データ {
    pub(crate) fn from状態(状態: &進行の定義の読み込みの状態) -> Self {
        match 状態 {
            進行の定義の読み込みの状態::無い => Self::無い,
            進行の定義の読み込みの状態::読めた => Self::読めた,
            進行の定義の読み込みの状態::読めない { 理由 } => Self::読めない { 理由: 理由.to_string() },
        }
    }
}
