//! @explain 人物定義の書く形: 最上位の区切りを、書かれた区切りListの順に並べて書くための、書く側だけの形。定義した区切りは人物定義から作り、知らない区切りは書かれた文字のまま書く。

use serde::ser::{Serialize, SerializeMap, Serializer};

use super::{RPGの会話素データ, つながり素データ, プロフィール素データ, 区切りの素データ, 定義した区切り, 書かれた区切り, 書かれた区切りList, 見出し素データ};
use crate::人物定義;

pub(super) struct 人物定義の書く形<'a> {
    定義: &'a 人物定義,
    書かれた区切りlist: &'a 書かれた区切りList,
}

impl<'a> 人物定義の書く形<'a> {
    pub(super) fn new(定義: &'a 人物定義, 書かれた区切りlist: &'a 書かれた区切りList) -> Self {
        Self { 定義, 書かれた区切りlist }
    }

    // @explain @contract 定義した区切り1つを、組を先頭にして書く。区切りに中身が無くても、書かれていた区切りは空の形で書く。
    fn serialize定義した区切り<M: SerializeMap>(&self, オブジェクト: &mut M, 区切り: 定義した区切り) -> Result<(), M::Error> {
        let 名前 = 区切り.名前();
        match 区切り {
            定義した区切り::見出し => オブジェクト.serialize_entry(名前, &見出し素データ::from見出し(self.定義.見出し()).to組つきの書く形()),
            定義した区切り::プロフィール => オブジェクト.serialize_entry(名前, &プロフィール素データ::from人物のプロフィール(self.定義.プロフィール()).to組つきの書く形()),
            定義した区切り::つながり => オブジェクト.serialize_entry(名前, &つながり素データ::from人物のつながり(self.定義.つながり()).to組つきの書く形()),
            定義した区切り::RPGの会話 => オブジェクト.serialize_entry(名前, &RPGの会話素データ::from人物のrpgの会話(self.定義.rpgの会話()).to組つきの書く形()),
        }
    }
}

impl Serialize for 人物定義の書く形<'_> {
    fn serialize<S: Serializer>(&self, 書き手: S) -> Result<S::Ok, S::Error> {
        let mut オブジェクト = 書き手.serialize_map(None)?;
        for 区切り in self.書かれた区切りlist.iter書かれた区切り() {
            match 区切り {
                書かれた区切り::定義した(定義した) => self.serialize定義した区切り(&mut オブジェクト, *定義した)?,
                書かれた区切り::知らない(知らない) => オブジェクト.serialize_entry(知らない.名前(), 知らない.書き戻す値())?,
            }
        }
        オブジェクト.end()
    }
}
