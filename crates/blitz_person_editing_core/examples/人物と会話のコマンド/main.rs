//! `cargo xtask check-people`・`judge-scenes`・`list-dialogue` から呼ばれる、人物のフォルダーと進行の定義を GUI なしで使う入口。
//! この入口は、引数を解析し、人物定義の核・`blitz_progress`・`blitz_rpg_conversation` の公開の関数を呼び、結果を出力するだけである。検査・名前から番号への変換・場面の判定・台詞の識別子の導出は、それぞれの関数が持つ。後で作る画面が同じ関数を呼べば、コマンドと画面は同じ結果になる。
//! 終了コードは、0 が成功、1 が検査の問題・判定できない・読めない(理由は標準出力。`--json` では `成功` の欄が偽)、2 が引数の誤り(理由は標準エラー)である。

#[path = "会話の出力.rs"]
mod 会話の出力;
#[path = "台詞の一覧.rs"]
mod 台詞の一覧;
#[path = "人物の選択.rs"]
mod 人物の選択;
#[path = "判定.rs"]
mod 判定;
#[path = "判定の出力.rs"]
mod 判定の出力;
#[path = "出力.rs"]
mod 出力;
#[path = "問題の出力.rs"]
mod 問題の出力;
#[path = "引数.rs"]
mod 引数;
#[path = "検査.rs"]
mod 検査;
#[path = "読み込み.rs"]
mod 読み込み;

use std::process::ExitCode;

use 引数::コマンド;
use 出力::出力の接頭辞;

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    match 引数::try_parse引数list(&引数list) {
        Err(エラー) => {
            eprintln!("{出力の接頭辞} 引数の誤り: {エラー}\n{}", 引数::使い方);
            ExitCode::from(2)
        }
        Ok(コマンド::検査(指定)) => 検査::人物のフォルダーを検査する(&指定),
        Ok(コマンド::判定 { 共通, 章, 時間帯 }) => 判定::場面を判定する(&共通, &章, &時間帯),
        Ok(コマンド::台詞の一覧(指定)) => 台詞の一覧::台詞の一覧を出す(&指定),
    }
}
