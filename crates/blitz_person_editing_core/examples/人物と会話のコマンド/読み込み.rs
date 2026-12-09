//! 人物のフォルダーを読む入口と、読めなかったときの出力。読む処理と検査は `人物のフォルダー::try_読む` が持ち、ここは呼んで結果を出すだけである。

use std::process::ExitCode;

use blitz_editor_core::プロジェクトフォルダー;
use blitz_file::絶対ディレクトリパス;
use blitz_person_editing_core::{人物のフォルダー, 人物のフォルダーのreadError, 読んだ人物のフォルダー};
use serde_json::{json, Map, Value};

use crate::引数::出力の形;
use crate::出力::{print結果のjson, 出力の接頭辞};
use crate::問題の出力::問題をjsonにする;

pub(super) fn try_読む(プロジェクト: &絶対ディレクトリパス) -> Result<読んだ人物のフォルダー, 人物のフォルダーのreadError> {
    人物のフォルダー::fromプロジェクトフォルダー(&プロジェクトフォルダー::new(プロジェクト.clone())).try_読む()
}

/// この関数は、読めなかった理由の問題の一覧を、標準出力へ出力する。終了コード1を返す。追加の欄mapは、コマンドが成功のときと同じく出したい欄(JSON のときだけ使う)である。
pub(super) fn 読めなかった結果を出して終わる(コマンド名: &str, 出力: 出力の形, 追加の欄map: Map<String, Value>, エラー: &人物のフォルダーのreadError) -> ExitCode {
    match 出力 {
        出力の形::Json => {
            let mut 欄map = Map::new();
            欄map.insert("コマンド".to_string(), json!(コマンド名));
            欄map.insert("成功".to_string(), json!(false));
            欄map.extend(追加の欄map);
            欄map.insert("問題".to_string(), Value::from(エラー.問題list().iter().map(問題をjsonにする).collect::<Vec<_>>()));
            print結果のjson(&Value::Object(欄map));
        }
        出力の形::人が読む => {
            println!("{出力の接頭辞} {コマンド名} が失敗した: 人物のフォルダーを読めない({}件の問題)", エラー.問題list().len());
            for 問題 in エラー.問題list() {
                println!("  - {問題}");
            }
        }
    }
    ExitCode::FAILURE
}
