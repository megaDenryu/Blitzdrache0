//! @explain 会話の行の表示用の素データ: 会話の行1つの通信の形。話者と文と、声の有無を持つ。

use blitz_person_editing_core::{会話の行, 声の有無Kind};
use serde::Serialize;

use crate::声の有無の素データkind::声の有無の素データKind;

/// @explain 会話の行の表示用の素データとは、ブラウザへ送る、会話の行1つの話者の名前と台詞の文と、その行の声のファイルの有無のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 会話の行の表示用の素データ {
    話者: String,
    文: String,
    声: 声の有無の素データKind,
}

impl 会話の行の表示用の素データ {
    pub(crate) fn from行と声の有無(行: &会話の行, 声: 声の有無Kind) -> Self {
        Self {
            話者: 行.話者().文字列().to_string(),
            文: 行.文().文字列().to_string(),
            声: 声の有無の素データKind::from声の有無kind(声),
        }
    }
}
