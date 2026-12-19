//! @explain 本番のゲームの実行ファイル。起動引数を集めて、エンジン自身の見本のゲームの入口を本体の入口へ渡して呼ぶだけである。開発用のものは何も差し込まない。

#![forbid(unsafe_code)]

use std::process::ExitCode;

use blitz_app::開発の道具;

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    blitz_app::起動引数に従って実行して終了コードを返す(&引数list, blitz_game_rules::ゲームの入口(), 開発の道具::default())
}
