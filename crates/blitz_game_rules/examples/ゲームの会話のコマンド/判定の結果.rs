//! @explain 判定の結果: 台本の人物全員について、指定した章と時間帯での人物の結果を並べた値。

use blitz_game_rules::町の会話;
use blitz_person::人物の名簿と台本;
use blitz_progress::{時間帯の名前, 章の名前};
use serde_json::{Value, json};

use crate::人物の結果::人物の結果;
use crate::出力::出力の接頭辞;

/// @explain 判定の結果とは、章と時間帯の名前と番号と、その時点での人物ごとの結果を、人物の識別子の昇順に並べた組のことである。
pub(super) struct 判定の結果 {
    章: String,
    章の番号: usize,
    時間帯: String,
    時間帯の番号: usize,
    人物list: Vec<人物の結果>,
}

impl 判定の結果 {
    /// @explain 章か時間帯の名前が台本の進行の定義に無いときは、理由の文を返す。
    pub(super) fn try_new(組: 人物の名簿と台本, 章: &章の名前, 時間帯: &時間帯の名前) -> Result<Self, String> {
        let (名簿, 台本) = 組.into名簿と台本();
        let 会話 = 町の会話::from台本(台本).try_時点を名前で合わせる(章, 時間帯).map_err(|エラー| エラー.to_string())?;
        let Some(時点) = 会話.今の時点() else {
            return Err("台本の進行の定義に、章か時間帯が1つも無い".to_string());
        };
        let (章の番号, 時間帯の番号) = (時点.時点().章().位置(), 時点.時点().時間帯().位置());
        let (人物list, _) = 名簿.人物list().iter().fold((Vec::new(), 会話), |(mut 人物list, 会話), 人物| {
            let (結果, 次の会話) = 人物の結果::new(会話, 人物.識別子(), 人物.名前());
            人物list.push(結果);
            (人物list, 次の会話)
        });
        Ok(Self {
            章: 章.文字列().to_string(),
            章の番号,
            時間帯: 時間帯.文字列().to_string(),
            時間帯の番号,
            人物list,
        })
    }

    pub(super) fn to_json(&self) -> Value {
        json!({
            "コマンド": "judge-scenes-in-game",
            "成功": true,
            "章": self.章,
            "章の番号": self.章の番号,
            "時間帯": self.時間帯,
            "時間帯の番号": self.時間帯の番号,
            "人物": self.人物list.iter().map(人物の結果::to_json).collect::<Vec<_>>(),
        })
    }

    pub(super) fn to行list(&self) -> Vec<String> {
        let mut 行list = vec![format!(
            "{出力の接頭辞} judge-scenes-in-game 章「{}」(番号{})・時間帯「{}」(番号{})で、ゲームの町の会話を通して判定した: {}人",
            self.章,
            self.章の番号,
            self.時間帯,
            self.時間帯の番号,
            self.人物list.len()
        )];
        行list.extend(self.人物list.iter().flat_map(人物の結果::to行list));
        行list
    }
}
