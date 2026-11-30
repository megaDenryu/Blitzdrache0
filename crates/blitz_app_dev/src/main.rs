//! ゲームの開発用の実行ファイル。本体(`blitz_app`)の入口へ開発用の画面を差し込んで呼ぶ。
//! 開発用の画面は起動の時点から画面の左上に重ね、F3で隠す。本体はこのクレートを知らず、本番の実行ファイルにこのクレートの中身は入らない。
//! 参照: `_doc/設計/本番と開発の実行ファイルの分け方の実装の設計.md`

#![forbid(unsafe_code)]

#[path = "ゲームの開発用の画面def.rs"]
mod ゲームの開発用の画面def;

use std::process::ExitCode;

use blitz_app::開発の道具;
use ゲームの開発用の画面def::ゲームの開発用の画面;

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    let 道具 = 開発の道具::default().with開発用の画面(Box::new(ゲームの開発用の画面::new()));
    blitz_app::起動引数に従って実行して終了コードを返す(&引数list, 道具)
}
