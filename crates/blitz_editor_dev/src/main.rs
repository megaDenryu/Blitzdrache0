//! この実行ファイルは、エディター自体を確かめる2つの起動の語(シーンビュー4つのGPU時間の計測と画面の自動テスト)を受けたときは、その開発用の起動を本体の入口へ渡して動かし、それ以外の引数のときは本体の本番の入口へ引数を渡して本番と同じに動かす。
//! 開発用の起動の終わり方から報告の行と終了コードを決めるのは、どちらの開発用の起動も同じ `print開発用の起動の終わり方` の1か所である。
#![forbid(unsafe_code)]

#[path = "シーンビュー4つのgpu時間の計測def.rs"]
mod シーンビュー4つのgpu時間の計測def;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "起動の指定def.rs"]
mod 起動の指定def;
#[path = "描く回数def.rs"]
mod 描く回数def;
#[path = "画面の自動テストdef.rs"]
mod 画面の自動テストdef;

use std::process::ExitCode;
use std::time::Instant;

use blitz_editor::起動の入口::{self, 開発用の起動の終わり方};
use シーンビュー4つのgpu時間の計測def::{シーンビュー4つのGPU時間の計測, シーンビュー4つのGPU時間の計測の計画};
use 画面の自動テストdef::画面の自動テスト;

fn main() -> ExitCode {
    let mut 引数 = std::env::args().skip(1).peekable();
    if 起動の指定def::計測の語か(引数.peek().map(String::as_str)) {
        return シーンビュー4つのgpu時間を計測する(引数.skip(1));
    }
    if 起動の指定def::画面の自動テストの語か(引数.peek().map(String::as_str)) {
        return 画面を自動テストする(引数.skip(1));
    }
    起動の入口::起動の引数に従って実行して終了コードを返す(引数)
}

// 計測の語の後の引数を解析し、計測フォルダーと既定の計画でシーンビュー4つのGPU時間の計測を本体の入口へ渡して動かす。
fn シーンビュー4つのgpu時間を計測する(計測の語の後の引数: impl Iterator<Item = String>) -> ExitCode {
    let フォルダー = match 起動の指定def::try_parse計測の語の後の引数(計測の語の後の引数) {
        Ok(フォルダー) => フォルダー,
        Err(理由) => {
            eprintln!("{理由}");
            return ExitCode::FAILURE;
        }
    };
    let 計画 = シーンビュー4つのGPU時間の計測の計画::default();
    let 条件 = 計画.to開発用の起動の条件(&フォルダー);
    let 計測 = シーンビュー4つのGPU時間の計測::from計画(計画);
    print開発用の起動の終わり方(起動の入口::開発用の起動を実行する(条件, Box::new(計測)), "GPU時間の計測を終える前にウィンドウが閉じられた")
}

// 画面の自動テストの語の後の引数を解析し、通しの自動テストフォルダーと計画で画面の自動テストを本体の入口へ渡して動かす。起動の時刻は、本体の入口へ渡す直前に読む。
fn 画面を自動テストする(語の後の引数: impl Iterator<Item = String>) -> ExitCode {
    let 指定 = match 起動の指定def::try_parse画面の自動テストの語の後の引数(語の後の引数) {
        Ok(指定) => 指定,
        Err(理由) => {
            eprintln!("{理由}");
            return ExitCode::FAILURE;
        }
    };
    let 自動テスト = 画面の自動テスト::from計画(指定.計画(), Instant::now());
    print開発用の起動の終わり方(起動の入口::開発用の起動を実行する(指定.to開発用の起動の条件(), Box::new(自動テスト)), "画面の自動テストを終える前にウィンドウが閉じられた")
}

// 開発用の起動の終わり方から、描き終えたなら報告の行を標準出力へ出して合否を終了コードにし、閉じられたなら閉じられたときの文を、失敗したなら理由を標準エラー出力へ出して失敗の終了コードにする。
fn print開発用の起動の終わり方(終わり方: 開発用の起動の終わり方, 閉じられたときの文: &str) -> ExitCode {
    match 終わり方 {
        開発用の起動の終わり方::描き終えた { 結果, 検証層の指摘件数 } => {
            for 行 in 結果.報告の行(検証層の指摘件数) {
                println!("{行}");
            }
            if 結果.合格したか(検証層の指摘件数) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        開発用の起動の終わり方::閉じられた => {
            eprintln!("{閉じられたときの文}");
            ExitCode::FAILURE
        }
        開発用の起動の終わり方::失敗した(理由) => {
            eprintln!("{理由}");
            ExitCode::FAILURE
        }
    }
}
