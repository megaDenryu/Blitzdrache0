//! 失敗の結果。人物のフォルダーを読めないときと、判定できないときの結果であり、終了コードは1である。

use std::process::ExitCode;

use blitz_person_editing_core::人物のフォルダーのreadError;
use serde_json::{Map, Value, json};

use crate::コマンド名::コマンド名;
use crate::出力::{出力できる結果, 出力の接頭辞};
use crate::問題の出力::問題をjsonにする;
use crate::進行の定義のファイルの案内::進行の定義のファイルの案内;

/// 失敗の内容とは、人物のフォルダーを読めなかったことか、判定などができなかった理由の文のどちらかのことである。
pub(super) enum 失敗の内容 {
    人物のフォルダーを読めない(人物のフォルダーのreadError),
    理由(String),
}

/// 失敗の結果とは、コマンドの名前と失敗の内容の組のことである。`check-people` だけは、進行の定義のファイルの案内も持つ(ファイルを置き忘れて名前の誤りが並ぶ場面で、利用者が置き忘れに気づくため)。
pub(super) struct 失敗の結果 {
    コマンド: コマンド名,
    内容: 失敗の内容,
    案内: Option<進行の定義のファイルの案内>,
}

impl 失敗の結果 {
    pub(super) fn new(コマンド: コマンド名, 内容: 失敗の内容, 案内: Option<進行の定義のファイルの案内>) -> Self {
        Self { コマンド, 内容, 案内 }
    }
}

impl 出力できる結果 for 失敗の結果 {
    fn to出力のjson(&self) -> Value {
        let mut 欄map = Map::new();
        欄map.insert("コマンド".to_string(), json!(self.コマンド.文字列()));
        欄map.insert("成功".to_string(), json!(false));
        if let Some(案内) = &self.案内 {
            案内.欄mapへ足す(&mut 欄map);
        }
        match &self.内容 {
            失敗の内容::人物のフォルダーを読めない(エラー) => {
                欄map.insert("問題".to_string(), Value::from(エラー.問題list().iter().map(問題をjsonにする).collect::<Vec<_>>()));
            }
            失敗の内容::理由(理由) => {
                欄map.insert("理由".to_string(), json!(理由));
            }
        }
        Value::Object(欄map)
    }

    fn to人が読む行list(&self) -> Vec<String> {
        match &self.内容 {
            失敗の内容::人物のフォルダーを読めない(エラー) => {
                let mut 行list = vec![format!("{出力の接頭辞} {} が失敗した: 人物のフォルダーを読めない({}件の問題)", self.コマンド.文字列(), エラー.問題list().len())];
                行list.extend(self.案内.iter().map(進行の定義のファイルの案内::to行));
                行list.extend(エラー.問題list().iter().map(|問題| format!("  - {問題}")));
                行list
            }
            失敗の内容::理由(理由) => vec![format!("{出力の接頭辞} {} が失敗した: {理由}", self.コマンド.文字列())],
        }
    }

    fn 終了コード(&self) -> ExitCode {
        ExitCode::FAILURE
    }
}
