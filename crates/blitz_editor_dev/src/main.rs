//! この実行ファイルは、シーンビュー4つのGPU時間を計測する起動の語を受けたときは自分で計測し、それ以外の引数のときは本体の入口へ引数を渡して本番と同じに動かす。
#![forbid(unsafe_code)]

#[path = "シーンビュー4つのgpu時間の計測def.rs"]
mod シーンビュー4つのgpu時間の計測def;
#[path = "起動の指定def.rs"]
mod 起動の指定def;
#[path = "描く回数def.rs"]
mod 描く回数def;
#[path = "画面の自動テストdef.rs"]
mod 画面の自動テストdef;

use std::process::ExitCode;

use blitz_editor::起動の入口::{self, 開発用の起動の終わり方};
use シーンビュー4つのgpu時間の計測def::{シーンビュー4つのGPU時間の計測, シーンビュー4つのGPU時間の計測の計画};

fn main() -> ExitCode {
    let mut 引数 = std::env::args().skip(1).peekable();
    if !起動の指定def::計測の語か(引数.peek().map(String::as_str)) {
        return 起動の入口::起動の引数に従って実行して終了コードを返す(引数);
    }
    let フォルダー = match 起動の指定def::try_parse計測の語の後の引数(引数.skip(1)) {
        Ok(フォルダー) => フォルダー,
        Err(理由) => {
            eprintln!("{理由}");
            return ExitCode::FAILURE;
        }
    };
    let 計画 = シーンビュー4つのGPU時間の計測の計画::default();
    let 条件 = 計画.to開発用の起動の条件(&フォルダー);
    let 計測 = シーンビュー4つのGPU時間の計測::from計画(計画);
    match 起動の入口::開発用の起動を実行する(条件, Box::new(計測)) {
        開発用の起動の終わり方::描き終えた { 結果, 検証層の指摘件数 } => {
            for 行 in 結果.報告の行(検証層の指摘件数) {
                println!("{行}");
            }
            if 結果.合格したか(検証層の指摘件数) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        開発用の起動の終わり方::閉じられた => {
            eprintln!("GPU時間の計測を終える前にウィンドウが閉じられた");
            ExitCode::FAILURE
        }
        開発用の起動の終わり方::失敗した(理由) => {
            eprintln!("{理由}");
            ExitCode::FAILURE
        }
    }
}
