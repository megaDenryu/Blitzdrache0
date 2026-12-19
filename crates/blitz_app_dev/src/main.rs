//! @explain @contract @see ゲームの開発用の実行ファイル。本体(`blitz_app`)の入口へ開発用の画面と、起動引数 `--input-script` で台本を渡されたときは開発用の入力の台本を差し込んで呼ぶ。
//! 開発用の画面は起動の時点から画面の左上に重ね、F3で隠す。入力の台本は、描画機会ごとに台本に書いたキーの操作をゲームへ与える。本体はこのクレートを知らず、本番の実行ファイルにこのクレートの中身は入らない。
//! 参照: `_doc/設計/本番と開発の実行ファイルの分け方の実装の設計.md`

#![forbid(unsafe_code)]

#[path = "ゲームの開発用の画面def.rs"]
mod ゲームの開発用の画面def;
#[path = "入力の台本def.rs"]
mod 入力の台本def;
#[path = "入力の台本の引数.rs"]
mod 入力の台本の引数;

use std::process::ExitCode;

use blitz_app::開発の道具;
use ゲームの開発用の画面def::ゲームの開発用の画面;

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    let (入力の台本, 残りの引数list) = match 入力の台本の引数::try_read入力の台本と残りの引数(引数list) {
        Ok(読んだもの) => 読んだもの,
        Err(理由) => {
            eprintln!("起動に失敗した: {理由}");
            return ExitCode::FAILURE;
        }
    };
    let 道具 = 開発の道具::default().with開発用の画面(Box::new(ゲームの開発用の画面::new()));
    let 道具 = match 入力の台本 {
        Some(台本) => 道具.with入力の台本(Box::new(台本)),
        None => 道具,
    };
    blitz_app::起動引数に従って実行して終了コードを返す(&残りの引数list, blitz_game_rules::ゲームの入口(), 道具)
}
