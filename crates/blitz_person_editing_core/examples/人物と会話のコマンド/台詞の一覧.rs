//! `list-dialogue`: 人物ごと・場面ごとに、場面の番号・名前で書いた条件・会話と2回目の会話の行(行の番号・話者・文・台詞の識別子)を出す。

use std::process::ExitCode;

use blitz_person_editing_core::進行に照らした人物;
use serde_json::{Map, Value, json};

use crate::人物の選択::try_人物を選ぶ;
use crate::会話の出力::{print会話, 会話をjsonにする, 条件をjsonにする, 条件を文にする};
use crate::出力::{print結果のjson, 出力の接頭辞, 失敗を出して終わる};
use crate::引数::{共通の指定, 出力の形};
use crate::読み込み::{try_読む, 読めなかった結果を出して終わる};

const コマンド名: &str = "list-dialogue";

pub(super) fn 台詞の一覧を出す(指定: &共通の指定) -> ExitCode {
    let フォルダー = match try_読む(&指定.プロジェクト) {
        Ok(フォルダー) => フォルダー,
        Err(エラー) => return 読めなかった結果を出して終わる(コマンド名, 指定.出力, Map::new(), &エラー),
    };
    let 人物list = match try_人物を選ぶ(&フォルダー, 指定.人物.as_ref()) {
        Ok(人物list) => 人物list,
        Err(理由) => return 失敗を出して終わる(コマンド名, 指定.出力, &理由),
    };
    match 指定.出力 {
        出力の形::Json => {
            let 人物のjson: Vec<Value> = 人物list.iter().map(人物をjsonにする).collect();
            print結果のjson(&json!({ "コマンド": コマンド名, "成功": true, "人物": 人物のjson }));
        }
        出力の形::人が読む => {
            println!("{出力の接頭辞} {コマンド名} {}人", 人物list.len());
            人物list.iter().for_each(print人物);
        }
    }
    ExitCode::SUCCESS
}

fn 人物をjsonにする(人物: &進行に照らした人物<'_>) -> Value {
    let 識別子 = 人物.定義().識別子();
    let 場面のjson: Vec<Value> = 人物
        .iter場面()
        .map(|場面| {
            json!({
                "場面番号": 場面.場面番号(),
                "条件": 条件をjsonにする(場面.場面().条件()),
                "会話": 会話をjsonにする(場面.場面().会話(), 識別子),
                "再度の会話": 場面.場面().再度の会話().map(|再度| 会話をjsonにする(再度, 識別子)),
            })
        })
        .collect();
    json!({ "人物の識別子": 識別子.文字列(), "名前": 人物.定義().名前().文字列(), "場面": 場面のjson })
}

fn print人物(人物: &進行に照らした人物<'_>) {
    let 識別子 = 人物.定義().識別子();
    println!("人物 {} {}", 識別子.文字列(), 人物.定義().名前().文字列());
    for 場面 in 人物.iter場面() {
        println!("  場面{}({})", 場面.場面番号(), 条件を文にする(場面.場面().条件()));
        print会話("会話", 場面.場面().会話(), 識別子);
        if let Some(再度) = 場面.場面().再度の会話() {
            print会話("2回目の会話", 再度, 識別子);
        }
    }
}
