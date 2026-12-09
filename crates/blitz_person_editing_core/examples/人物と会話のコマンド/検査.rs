//! `check-people`: 人物のフォルダーと進行の定義を読んで検査し、問題を全部並べる。問題が無ければ、人物の件数・章と時間帯の数・読み飛ばした区切りを出す。

use std::process::ExitCode;

use blitz_editor_core::プロジェクトフォルダー;
use blitz_person_editing_core::読んだ人物のフォルダー;
use blitz_progress_editing_core::進行のフォルダー;
use serde_json::{Map, Value, json};

use crate::出力::{print結果のjson, 出力の接頭辞};
use crate::引数::{共通の指定, 出力の形};
use crate::読み込み::{try_読む, 読めなかった結果を出して終わる};

const コマンド名: &str = "check-people";

pub(super) fn 人物のフォルダーを検査する(指定: &共通の指定) -> ExitCode {
    let 進行 = 進行のフォルダー::fromプロジェクトフォルダー(&プロジェクトフォルダー::new(指定.プロジェクト.clone()));
    let 進行の定義のファイルの欄map = 進行の定義のファイルの欄mapを作る(&進行);
    match try_読む(&指定.プロジェクト) {
        Err(エラー) => 読めなかった結果を出して終わる(コマンド名, 指定.出力, 進行の定義のファイルの欄map, &エラー),
        Ok(フォルダー) => {
            match 指定.出力 {
                出力の形::Json => print結果のjson(&成功のjson(進行の定義のファイルの欄map, &フォルダー)),
                出力の形::人が読む => print成功(&進行, &フォルダー),
            }
            ExitCode::SUCCESS
        }
    }
}

fn 進行の定義のファイルの欄mapを作る(進行: &進行のフォルダー) -> Map<String, Value> {
    let mut 欄map = Map::new();
    欄map.insert("進行の定義のファイル".to_string(), json!(進行.ファイル().to_string()));
    欄map.insert("進行の定義のファイルがある".to_string(), json!(進行.ファイル().在るか()));
    欄map
}

fn 成功のjson(進行の定義のファイルの欄map: Map<String, Value>, フォルダー: &読んだ人物のフォルダー) -> Value {
    let 定義 = フォルダー.進行の定義();
    let 読み飛ばした区切りlist: Vec<Value> = フォルダー
        .読み飛ばした区切りlist()
        .iter()
        .map(|読み飛ばし| json!({ "ファイル": 読み飛ばし.ファイル().to_string(), "区切りの名前": 読み飛ばし.区切りの名前list() }))
        .collect();
    let mut 欄map = Map::new();
    欄map.insert("コマンド".to_string(), json!(コマンド名));
    欄map.insert("成功".to_string(), json!(true));
    欄map.extend(進行の定義のファイルの欄map);
    欄map.insert("章の数".to_string(), json!(定義.章list().len()));
    欄map.insert("時間帯の数".to_string(), json!(定義.時間帯list().len()));
    欄map.insert("人物の数".to_string(), json!(フォルダー.iter人物定義().len()));
    欄map.insert("読み飛ばした区切り".to_string(), Value::from(読み飛ばした区切りlist));
    欄map.insert("問題".to_string(), json!([]));
    Value::Object(欄map)
}

fn print成功(進行: &進行のフォルダー, フォルダー: &読んだ人物のフォルダー) {
    let 定義 = フォルダー.進行の定義();
    let ファイルの状態 = if 進行.ファイル().在るか() {
        "ある"
    } else {
        "無い。章も時間帯も0件の進行の定義として読んだ"
    };
    println!("{出力の接頭辞} {コマンド名} 検査に通った");
    println!("進行の定義のファイル: {}({ファイルの状態})", 進行.ファイル());
    println!("章: {}件、時間帯: {}件", 定義.章list().len(), 定義.時間帯list().len());
    println!("人物: {}人", フォルダー.iter人物定義().len());
    for 読み飛ばし in フォルダー.読み飛ばした区切りlist() {
        println!("人物定義の知らない区切りを読み飛ばした: {}: {}", 読み飛ばし.ファイル(), 読み飛ばし.区切りの名前list().join("、"));
    }
}
