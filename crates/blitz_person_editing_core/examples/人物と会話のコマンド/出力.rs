//! 3つのコマンドが共通で使う、結果の出力の道具。結果は標準出力へ書く。`--json` のときは JSON の値を1つだけ書く。

use std::process::ExitCode;

use serde_json::{Value, json};

use crate::引数::出力の形;

pub(super) const 出力の接頭辞: &str = "[人物と会話のコマンド]";

/// この関数は、JSON の値を、標準出力へ整えた形で1つだけ書く。
pub(super) fn print結果のjson(値: &Value) {
    println!("{値:#}");
}

/// この関数は、読めない・判定できないなどの失敗を、標準出力へ出力する。終了コード1を返す。
pub(super) fn 失敗を出して終わる(コマンド名: &str, 出力: 出力の形, 理由: &str) -> ExitCode {
    match 出力 {
        出力の形::Json => print結果のjson(&json!({ "コマンド": コマンド名, "成功": false, "理由": 理由 })),
        出力の形::人が読む => println!("{出力の接頭辞} {コマンド名} が失敗した: {理由}"),
    }
    ExitCode::FAILURE
}
