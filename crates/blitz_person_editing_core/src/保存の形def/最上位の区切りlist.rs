//! 最上位の区切りの List: 人物定義の最上位のオブジェクトを、区切りの名前と値の組の List として、ファイルに書かれた順のまま読む。
//!
//! 順を保つのは、知らない区切りの名前を、ファイルの中の並び順で結果に残すためである。JSON の対応表(`serde_json::Map`)はキーの順に並べ替えるので使わない。

use std::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::Value;

// 組のキーの前の書き方。新しい形式なので受け入れない。
const 前の書き方の組のキー: &str = "版";

pub(super) struct 最上位の区切りList(pub(super) Vec<(String, Value)>);

impl<'de> Deserialize<'de> for 最上位の区切りList {
    fn deserialize<D: Deserializer<'de>>(デシリアライザ: D) -> Result<Self, D::Error> {
        デシリアライザ.deserialize_map(最上位の区切りListの読み手)
    }
}

struct 最上位の区切りListの読み手;

impl<'de> Visitor<'de> for 最上位の区切りListの読み手 {
    type Value = 最上位の区切りList;

    fn expecting(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str("区切りの名前をキーにしたオブジェクト")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut 入口: A) -> Result<Self::Value, A::Error> {
        let mut 区切りlist: Vec<(String, Value)> = Vec::new();
        while let Some((名前, 値)) = 入口.next_entry::<String, Value>()? {
            if 名前 == 前の書き方の組のキー {
                return Err(serde::de::Error::custom("組のキーは リリースバージョン と 開発バージョン で書く(前の書き方のキー 版 は使えない)"));
            }
            if 区切りlist.iter().any(|(既に読んだ名前, _)| *既に読んだ名前 == 名前) {
                return Err(serde::de::Error::custom(format!("区切り {名前} が2回書かれている")));
            }
            区切りlist.push((名前, 値));
        }
        Ok(最上位の区切りList(区切りlist))
    }
}
