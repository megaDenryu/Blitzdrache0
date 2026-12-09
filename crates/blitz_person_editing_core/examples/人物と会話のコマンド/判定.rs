//! `judge-scenes`: 章と時間帯の名前を進行の定義の番号へ変換して出し、人物ごとに、判定(当たる場面が無い・当たったが話しかけられない・話しかけられる)と当たった場面と、1回目と2回目に出る会話と、警告を出す。

use blitz_person_editing_core::{人物の識別子, 場面の警告, 読んだ人物のフォルダー, 進行に照らした人物, 進行に照らした場面};
use blitz_progress::{時間帯の名前, 章の名前, 進行の時点};
use blitz_rpg_conversation::会話の場面の判定;
use serde_json::{Value, json};

use crate::コマンド名::コマンド名;
use crate::人物の選択::try_人物を選ぶ;
use crate::出力::{出力できる結果, 出力の接頭辞, 成功結果の欄map};
use crate::判定の出力::{人物の判定をjsonにする, 人物の判定を行listにする};
use crate::警告の出力::{警告listをjsonにする, 警告listを行listにする};

/// 判定の結果とは、章と時間帯の名前と、その時点での人物ごとの判定と、その人物たちの警告の組のことである。
pub(super) struct 判定の結果<'フォルダー> {
    章: String,
    時間帯: String,
    時点: 進行の時点,
    判定list: Vec<(進行に照らした人物<'フォルダー>, 会話の場面の判定<進行に照らした場面<'フォルダー>>)>,
    警告list: Vec<場面の警告<'フォルダー>>,
}

impl<'フォルダー> 判定の結果<'フォルダー> {
    /// 章と時間帯の名前が進行の定義に無いか、指定の人物がフォルダーに無いときは、理由の文を返す。
    pub(super) fn try_new(フォルダー: &'フォルダー 読んだ人物のフォルダー, 指定: Option<&人物の識別子>, 章: &章の名前, 時間帯: &時間帯の名前) -> Result<Self, String> {
        let 時点 = フォルダー.進行の定義().try_時点を特定する(章, 時間帯).map_err(|エラー| エラー.to_string())?;
        let 判定list: Vec<_> = try_人物を選ぶ(フォルダー, 指定)?
            .into_iter()
            .map(|人物| {
                let 判定 = 会話の場面の判定::from場面list(&時点, 人物.iter場面());
                (人物, 判定)
            })
            .collect();
        let 警告list = 判定list.iter().flat_map(|(人物, _)| 人物.場面の警告list()).collect();
        Ok(Self {
            章: 章.文字列().to_string(),
            時間帯: 時間帯.文字列().to_string(),
            時点,
            判定list,
            警告list,
        })
    }
}

impl 出力できる結果 for 判定の結果<'_> {
    fn to出力のjson(&self) -> Value {
        let mut 欄map = 成功結果の欄map(コマンド名::判定);
        欄map.insert("章".to_string(), json!(self.章));
        欄map.insert("章の番号".to_string(), json!(self.時点.章().位置()));
        欄map.insert("時間帯".to_string(), json!(self.時間帯));
        欄map.insert("時間帯の番号".to_string(), json!(self.時点.時間帯().位置()));
        欄map.insert("人物".to_string(), Value::from(self.判定list.iter().map(|(人物, 判定)| 人物の判定をjsonにする(人物, 判定)).collect::<Vec<_>>()));
        欄map.insert("警告".to_string(), 警告listをjsonにする(&self.警告list));
        Value::Object(欄map)
    }

    fn to人が読む行list(&self) -> Vec<String> {
        let mut 行list = vec![format!(
            "{出力の接頭辞} {} 章「{}」(番号{})・時間帯「{}」(番号{})で判定した: {}人",
            コマンド名::判定.文字列(),
            self.章,
            self.時点.章().位置(),
            self.時間帯,
            self.時点.時間帯().位置(),
            self.判定list.len()
        )];
        for (人物, 判定) in &self.判定list {
            行list.extend(人物の判定を行listにする(人物, 判定));
        }
        行list.extend(警告listを行listにする(&self.警告list, ""));
        行list
    }
}
