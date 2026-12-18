//! @explain @contract 改行なしで書く: 保存の形の値1つを、字下げを使わず1行の JSON として書くための包み。会話の行・章の範囲・時間帯・変える手が、見本と同じ1行の形で書かれるために使う。

use serde::ser::Error as _;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::value::RawValue;

use super::改行なしの書き方;

// @explain 読むときは、包まれた値をそのまま読む。書くときだけ、包んだ値を改行なしの書き方で1行に整える。
#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct 改行なしで書く<値>(値);

impl<値> 改行なしで書く<値> {
    pub(super) fn new(値: 値) -> Self {
        Self(値)
    }

    pub(super) fn into値(self) -> 値 {
        self.0
    }
}

impl<値: Serialize> Serialize for 改行なしで書く<値> {
    fn serialize<S: Serializer>(&self, 書き手: S) -> Result<S::Ok, S::Error> {
        let mut バイト列 = Vec::new();
        let mut 改行なしの書き手 = serde_json::Serializer::with_formatter(&mut バイト列, 改行なしの書き方::default());
        self.0.serialize(&mut 改行なしの書き手).map_err(S::Error::custom)?;
        let 文字列 = String::from_utf8(バイト列).map_err(S::Error::custom)?;
        // @explain 書き出す側の整形が字下げを足さないよう、1行にした文字を文字のまま渡す。
        RawValue::from_string(文字列).map_err(S::Error::custom)?.serialize(書き手)
    }
}
