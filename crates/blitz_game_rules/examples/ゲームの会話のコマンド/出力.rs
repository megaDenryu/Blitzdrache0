//! 結果の出力の道具。結果は標準出力へ書く。`--json` のときは JSON の値を1つだけ書く。人が読む文と JSON の2択の分岐は、`print結果` の1か所だけにある。

use std::process::ExitCode;

use serde_json::{Value, json};

use crate::コマンドの指定::出力の形;

pub(super) const 出力の接頭辞: &str = "[ゲームの会話のコマンド]";

/// この関数は、結果の JSON と人が読む行のListのうち、出力の形が選ぶほうを標準出力へ書く。
pub(super) fn print結果(json: &Value, 行list: &[String], 形: 出力の形) {
    match 形 {
        出力の形::Json => println!("{json:#}"),
        出力の形::人が読む文 => 行list.iter().for_each(|行| println!("{行}")),
    }
}

/// この関数は、失敗の理由を、成功の欄が偽の JSON と、1行の文で出し、終了コード1を返す。
pub(super) fn print失敗(理由: &str, 形: 出力の形) -> ExitCode {
    let json = json!({ "コマンド": "judge-scenes-in-game", "成功": false, "理由": 理由 });
    print結果(&json, &[format!("{出力の接頭辞} judge-scenes-in-game が失敗した: {理由}")], 形);
    ExitCode::FAILURE
}
