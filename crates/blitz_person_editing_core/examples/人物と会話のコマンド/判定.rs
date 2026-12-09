//! `judge-scenes`: 章と時間帯の名前を進行の定義の番号へ変換して出し、人物ごとに、判定(当たる場面が無い・当たったが話しかけられない・話しかけられる)と当たった場面を出す。

use std::process::ExitCode;

use blitz_progress::{時間帯の名前, 章の名前};
use blitz_rpg_conversation::会話の場面の判定;
use serde_json::{Map, Value, json};

use crate::人物の選択::try_人物を選ぶ;
use crate::出力::{print結果のjson, 出力の接頭辞, 失敗を出して終わる};
use crate::判定の出力::{print人物の判定, 人物の判定をjsonにする};
use crate::引数::{共通の指定, 出力の形};
use crate::読み込み::{try_読む, 読めなかった結果を出して終わる};

const コマンド名: &str = "judge-scenes";

pub(super) fn 場面を判定する(指定: &共通の指定, 章: &章の名前, 時間帯: &時間帯の名前) -> ExitCode {
    let フォルダー = match try_読む(&指定.プロジェクト) {
        Ok(フォルダー) => フォルダー,
        Err(エラー) => return 読めなかった結果を出して終わる(コマンド名, 指定.出力, Map::new(), &エラー),
    };
    let 時点 = match フォルダー.進行の定義().try_時点を特定する(章, 時間帯) {
        Ok(時点) => 時点,
        Err(エラー) => return 失敗を出して終わる(コマンド名, 指定.出力, &エラー.to_string()),
    };
    let 人物list = match try_人物を選ぶ(&フォルダー, 指定.人物.as_ref()) {
        Ok(人物list) => 人物list,
        Err(理由) => return 失敗を出して終わる(コマンド名, 指定.出力, &理由),
    };
    let 判定list: Vec<_> = 人物list.iter().map(|人物| (人物, 会話の場面の判定::from場面list(&時点, 人物.iter場面()))).collect();
    match 指定.出力 {
        出力の形::Json => {
            let 人物のjson: Vec<Value> = 判定list.iter().map(|(人物, 判定)| 人物の判定をjsonにする(人物, 判定)).collect();
            print結果のjson(&json!({
                "コマンド": コマンド名,
                "成功": true,
                "章": 章.文字列(),
                "章の番号": 時点.章().位置(),
                "時間帯": 時間帯.文字列(),
                "時間帯の番号": 時点.時間帯().位置(),
                "人物": 人物のjson,
            }));
        }
        出力の形::人が読む => {
            println!(
                "{出力の接頭辞} {コマンド名} 章「{}」(番号{})・時間帯「{}」(番号{})で判定した: {}人",
                章.文字列(),
                時点.章().位置(),
                時間帯.文字列(),
                時点.時間帯().位置(),
                判定list.len()
            );
            for (人物, 判定) in &判定list {
                print人物の判定(人物, 判定);
            }
        }
    }
    ExitCode::SUCCESS
}
