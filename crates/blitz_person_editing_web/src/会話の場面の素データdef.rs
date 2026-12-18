//! @explain 会話の場面の素データ: 場面1つの中身(条件・居場所・様子・2つの会話)を、ブラウザが送る通信の形。場面を足すコマンドが持つ。

use blitz_person_editing_core::{会話, 会話の場面, 場所の名前, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;
use crate::会話の行の素データdef::会話の行の素データ;
use crate::場面の条件の素データdef::場面の条件の素データ;

/// @explain @contract 会話の場面の素データとは、ブラウザが送る、場面1つの条件・居場所・様子・1回目の会話・2回目の会話(書かないときは null)のことである。複写して足すときは、複写元の場面の中身を、そのまま送る。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 会話の場面の素データ {
    条件: 場面の条件の素データ,
    居場所: Option<String>,
    様子: Option<String>,
    会話: Vec<会話の行の素データ>,
    もう一度話すときの会話: Option<Vec<会話の行の素データ>>,
}

impl 会話の場面の素データ {
    pub(crate) fn try_into会話の場面(self) -> Result<会話の場面, 人物定義のコマンドの素データの変換Error> {
        Ok(会話の場面::new(Self::try_into会話(self.会話)?)
            .with条件(self.条件.try_into場面の条件()?)
            .with居場所の欄(self.居場所.map(場所の名前::try_new).transpose()?)
            .with様子の欄(self.様子.map(空でない文字列::try_new).transpose()?)
            .withもう一度話すときの会話の欄(self.もう一度話すときの会話.map(Self::try_into会話).transpose()?))
    }

    fn try_into会話(行list: Vec<会話の行の素データ>) -> Result<会話, 人物定義のコマンドの素データの変換Error> {
        Ok(会話::new(行list.into_iter().map(会話の行の素データ::try_into会話の行).collect::<Result<Vec<_>, _>>()?))
    }
}
