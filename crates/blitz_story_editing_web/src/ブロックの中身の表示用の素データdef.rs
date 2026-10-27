//! ブロックの中身の表示用の素データ: 地の文・台詞・場面区切りを、欄 `種類` でタグを付けた和にした通信の形。

use blitz_story_editing_core::ブロックの中身;
use serde::Serialize;

/// ブロックの中身の表示用の素データとは、ブラウザへ送る、ブロックの中身の通信の形のことである。欄 `種類` が地の文・台詞・場面区切りのどれかを表す。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum ブロックの中身の表示用の素データ {
    /// 地の文。
    地の文 {
        /// 地の文の文。
        文: String,
    },
    /// 台詞。
    台詞 {
        /// 台詞の話者の識別子。話者を決めていないときは null である。
        話者識別子: Option<String>,
        /// 台詞の文。
        文: String,
    },
    /// 場面の区切り。
    場面区切り,
}

impl ブロックの中身の表示用の素データ {
    pub(crate) fn fromブロックの中身(中身: &ブロックの中身) -> Self {
        match 中身 {
            ブロックの中身::地の文 { 文 } => Self::地の文 { 文: 文.文字列().to_string() },
            ブロックの中身::台詞 { 話者, 文 } => Self::台詞 {
                話者識別子: 話者.as_ref().map(|話者| 話者.文字列().to_string()),
                文: 文.文字列().to_string(),
            },
            ブロックの中身::場面区切り => Self::場面区切り,
        }
    }
}
