//! `check-people`: 人物のフォルダーと進行の定義を読んで検査し、問題を全部並べる。問題が無ければ、進行の定義のファイルの状態・章と時間帯の名前・人物の件数・読み飛ばした区切り・全員の警告を出す。

use blitz_person_editing_core::{場面の警告, 読んだ人物のフォルダー};
use serde_json::{Value, json};

use crate::コマンド名::コマンド名;
use crate::出力::{出力できる結果, 出力の接頭辞, 成功結果の欄map};
use crate::警告の出力::{警告listをjsonにする, 警告listを行listにする};
use crate::進行の定義のファイルの案内::進行の定義のファイルの案内;

/// 検査の結果とは、検査に通ったフォルダーと、進行の定義のファイルの案内と、全員の警告の組のことである。
pub(super) struct 検査の結果<'フォルダー> {
    フォルダー: &'フォルダー 読んだ人物のフォルダー,
    案内: 進行の定義のファイルの案内,
    警告list: Vec<場面の警告<'フォルダー>>,
}

impl<'フォルダー> 検査の結果<'フォルダー> {
    pub(super) fn new(フォルダー: &'フォルダー 読んだ人物のフォルダー, 案内: 進行の定義のファイルの案内) -> Self {
        let 警告list = フォルダー.iter進行に照らした人物().flat_map(|人物| 人物.場面の警告list()).collect();
        Self { フォルダー, 案内, 警告list }
    }

    fn 章の名前list(&self) -> Vec<&str> {
        self.フォルダー.進行の定義().章list().iter().map(|名前| 名前.文字列()).collect()
    }

    fn 時間帯の名前list(&self) -> Vec<&str> {
        self.フォルダー.進行の定義().時間帯list().iter().map(|名前| 名前.文字列()).collect()
    }
}

impl 出力できる結果 for 検査の結果<'_> {
    fn to出力のjson(&self) -> Value {
        let mut 欄map = 成功結果の欄map(コマンド名::検査);
        self.案内.欄mapへ足す(&mut 欄map);
        欄map.insert("章".to_string(), json!(self.章の名前list()));
        欄map.insert("時間帯".to_string(), json!(self.時間帯の名前list()));
        欄map.insert("章の数".to_string(), json!(self.章の名前list().len()));
        欄map.insert("時間帯の数".to_string(), json!(self.時間帯の名前list().len()));
        欄map.insert("人物の数".to_string(), json!(self.フォルダー.iter人物定義().len()));
        let 読み飛ばした区切りlist: Vec<Value> = self
            .フォルダー
            .読み飛ばした区切りlist()
            .iter()
            .map(|読み飛ばし| json!({ "ファイル": 読み飛ばし.ファイル().to_string(), "区切りの名前": 読み飛ばし.区切りの名前list() }))
            .collect();
        欄map.insert("読み飛ばした区切り".to_string(), Value::from(読み飛ばした区切りlist));
        欄map.insert("問題".to_string(), json!([]));
        欄map.insert("警告".to_string(), 警告listをjsonにする(&self.警告list));
        Value::Object(欄map)
    }

    fn to人が読む行list(&self) -> Vec<String> {
        let (章list, 時間帯list) = (self.章の名前list(), self.時間帯の名前list());
        let mut 行list = vec![
            format!("{出力の接頭辞} {} 検査に通った", コマンド名::検査.文字列()),
            self.案内.to行(),
            format!("章: {}件({})、時間帯: {}件({})", 章list.len(), 章list.join("・"), 時間帯list.len(), 時間帯list.join("・")),
            format!("人物: {}人", self.フォルダー.iter人物定義().len()),
        ];
        for 読み飛ばし in self.フォルダー.読み飛ばした区切りlist() {
            行list.push(format!("人物定義の知らない区切りを読み飛ばした: {}: {}", 読み飛ばし.ファイル(), 読み飛ばし.区切りの名前list().join("、")));
        }
        行list.extend(警告listを行listにする(&self.警告list, ""));
        行list
    }
}
