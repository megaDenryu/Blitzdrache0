//! `list-dialogue`: 人物ごと・場面ごとに、場面の番号・名前で書いた条件・会話と2回目の会話の行(行の番号・話者・文・台詞の識別子)を出す。

use blitz_person_editing_core::{人物の識別子, 読んだ人物のフォルダー, 進行に照らした人物};
use serde_json::{Value, json};

use crate::コマンド名::コマンド名;
use crate::人物の選択::try_人物を選ぶ;
use crate::会話の出力::{会話の行list, 会話をjsonにする, 条件をjsonにする, 条件を文にする};
use crate::出力::{出力できる結果, 出力の接頭辞, 成功結果の欄map};

/// 台詞の一覧の結果とは、出す人物の List のことである。
pub(super) struct 台詞の一覧の結果<'フォルダー> {
    人物list: Vec<進行に照らした人物<'フォルダー>>,
}

impl<'フォルダー> 台詞の一覧の結果<'フォルダー> {
    /// 指定の人物がフォルダーに無いときは、理由の文を返す。
    pub(super) fn try_new(フォルダー: &'フォルダー 読んだ人物のフォルダー, 指定: Option<&人物の識別子>) -> Result<Self, String> {
        Ok(Self {
            人物list: try_人物を選ぶ(フォルダー, 指定)?
        })
    }
}

impl 出力できる結果 for 台詞の一覧の結果<'_> {
    fn to出力のjson(&self) -> Value {
        let mut 欄map = 成功結果の欄map(コマンド名::台詞の一覧);
        欄map.insert("人物".to_string(), Value::from(self.人物list.iter().map(人物をjsonにする).collect::<Vec<_>>()));
        Value::Object(欄map)
    }

    fn to人が読む行list(&self) -> Vec<String> {
        let mut 行list = vec![format!("{出力の接頭辞} {} {}人", コマンド名::台詞の一覧.文字列(), self.人物list.len())];
        行list.extend(self.人物list.iter().flat_map(人物の行list));
        行list
    }
}

fn 人物をjsonにする(人物: &進行に照らした人物<'_>) -> Value {
    let 識別子 = 人物.定義().識別子();
    let 場面のjson_list: Vec<Value> = 人物
        .iter場面()
        .map(|場面| {
            json!({
                "場面番号": 場面.場面の番号().to1始まりの場面番号(),
                "条件": 条件をjsonにする(場面.場面().条件()),
                "会話": 会話をjsonにする(場面.場面().会話(), 識別子),
                "再度の会話": 場面.場面().もう一度話すときの会話().map(|再度| 会話をjsonにする(再度, 識別子)),
            })
        })
        .collect();
    json!({ "人物の識別子": 識別子.文字列(), "名前": 人物.定義().名前().文字列(), "場面": 場面のjson_list })
}

fn 人物の行list(人物: &進行に照らした人物<'_>) -> Vec<String> {
    let 識別子 = 人物.定義().識別子();
    let mut 行list = vec![format!("人物 {} {}", 識別子.文字列(), 人物.定義().名前().文字列())];
    for 場面 in 人物.iter場面() {
        行list.push(format!("  場面{}({})", 場面.場面の番号().to1始まりの場面番号(), 条件を文にする(場面.場面().条件())));
        行list.extend(会話の行list("会話", 場面.場面().会話(), 識別子, "    "));
        if let Some(再度) = 場面.場面().もう一度話すときの会話() {
            行list.extend(会話の行list("2回目の会話", 再度, 識別子, "    "));
        }
    }
    行list
}
