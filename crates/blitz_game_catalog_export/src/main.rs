//! @explain @see エンジンの見本のゲームの目録を書き出す実行ファイル。見本の一覧(`blitz_game_rules::目録に載せる型list()`)をライブラリへ渡す。feature editor のときだけ組む。

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    blitz_game_catalog_export::起動の引数に従って目録を書き出して終了コードを返す(std::env::args_os().skip(1), blitz_game_rules::目録に載せる型list())
}
