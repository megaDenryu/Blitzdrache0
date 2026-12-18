//! @explain @contract @coupled `cargo xtask judge-scenes-in-game` から呼ばれるコマンドの入口。ベイクした実行時アセットの台本を読み込み、ゲームの中で話しかけるときと同じ `町の会話` の公開メソッドを使って、人物ごとの判定と1回目・2回目に出る会話を出力する。
//! この入口は、引数を解析し、実行時アセットのカタログから名簿と台本の組を読み、`町の会話` のメソッドを呼び、結果を出力するだけである。判定と会話の選び方の規則は `blitz_rpg_conversation` が、時点と話した回数の扱いは `町の会話` が持つ。
//! JSON の人物の欄は、`judge-scenes` と同じ名前と形である。ベイクした台本の人物は全員が配置のある人物なので、`judge-scenes` の出力と比べるときは、配置が真の人物だけを比べる。
//! 終了コードは、0 が正常終了(結果を出力できた)、1 がカタログか組を読めない・章か時間帯の名前が進行の定義に無い(理由は標準出力。`--json` では `成功` の欄が偽)、2 が引数の誤り(理由は標準エラー)である。

#[path = "コマンドの指定.rs"]
mod コマンドの指定;
#[path = "人物の結果.rs"]
mod 人物の結果;
#[path = "人物の結果の出力.rs"]
mod 人物の結果の出力;
#[path = "会話の出力.rs"]
mod 会話の出力;
#[path = "出力.rs"]
mod 出力;
#[path = "判定の結果.rs"]
mod 判定の結果;
#[path = "実行.rs"]
mod 実行;
#[path = "引数.rs"]
mod 引数;
#[path = "読み込み.rs"]
mod 読み込み;

use std::process::ExitCode;

use 出力::出力の接頭辞;

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    match 引数::try_parse引数list(&引数list) {
        Err(エラー) => {
            eprintln!("{出力の接頭辞} 引数の誤り: {エラー}\n{}", 引数::使い方());
            ExitCode::from(2)
        }
        Ok(指定) => 実行::指定を実行する(&指定),
    }
}
