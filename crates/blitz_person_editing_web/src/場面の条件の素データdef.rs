//! @explain 場面の条件の素データ: 会話の場面の条件(章の範囲と時間帯の List)を、ブラウザと取り交わす通信の形。表示用の素データとコマンドの素データの両方が使う。

use blitz_person_editing_core::{場面の条件, 章の範囲};
use blitz_progress::{時間帯の名前, 章の名前};
use serde::{Deserialize, Serialize};

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;

/// @explain @contract 場面の条件の素データとは、会話の場面を有効にする、始まりの章と終わりの章(省くと null)と、時間帯の名前の List(空ならどの時間帯でも)のことである。章と時間帯は、進行の定義の名前で書く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 場面の条件の素データ {
    始まりの章: Option<String>,
    終わりの章: Option<String>,
    時間帯list: Vec<String>,
}

impl 場面の条件の素データ {
    pub(crate) fn from条件(条件: &場面の条件) -> Self {
        Self {
            始まりの章: 条件.章().始まりの章().map(|章| 章.文字列().to_string()),
            終わりの章: 条件.章().終わりの章().map(|章| 章.文字列().to_string()),
            時間帯list: 条件.時間帯list().iter().map(|時間帯| 時間帯.文字列().to_string()).collect(),
        }
    }

    pub(crate) fn try_into場面の条件(self) -> Result<場面の条件, 人物定義のコマンドの素データの変換Error> {
        let 範囲 = 章の範囲::default();
        let 範囲 = match self.始まりの章.map(章の名前::try_new).transpose()? {
            Some(始まり) => 範囲.with始まりの章(始まり),
            None => 範囲,
        };
        let 範囲 = match self.終わりの章.map(章の名前::try_new).transpose()? {
            Some(終わり) => 範囲.with終わりの章(終わり),
            None => 範囲,
        };
        let 時間帯list = self.時間帯list.into_iter().map(時間帯の名前::try_new).collect::<Result<Vec<_>, _>>()?;
        Ok(場面の条件::default().with章(範囲).with時間帯list(時間帯list))
    }
}
