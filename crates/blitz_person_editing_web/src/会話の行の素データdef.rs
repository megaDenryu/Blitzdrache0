//! @explain 会話の行の素データ: 会話の行1つ(話者と文)を、ブラウザが送る通信の形。場面ごと足すコマンドが持つ。

use blitz_person_editing_core::{会話の行, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;

/// @explain @contract 会話の行の素データとは、ブラウザが送る、会話の行1つの話者の名前と台詞の文のことである。どちらも空でない文字列でなければならない。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 会話の行の素データ {
    話者: String,
    文: String,
}

impl 会話の行の素データ {
    pub(crate) fn try_into会話の行(self) -> Result<会話の行, 人物定義のコマンドの素データの変換Error> {
        Ok(会話の行::new(空でない文字列::try_new(self.話者)?, 空でない文字列::try_new(self.文)?))
    }
}
