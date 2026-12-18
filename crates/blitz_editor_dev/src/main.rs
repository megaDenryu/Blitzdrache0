//! @explain @contract この実行ファイルは、シーンビュー4つのGPU時間の計測・画面の自動テスト・再生の台本のいずれかの起動引数を受けたときは、その開発用の起動を本体の入口へ渡して動かし、それ以外の引数のときは本体の入口へ引数を渡して本番と同様に動かす。
//! 開発用の起動の終わり方Resultから報告の行と終了コードを決めるのは、どの開発用の起動も同じ `開発用の起動の報告をprintして終了コードを返す` の1か所である。失敗の理由を標準エラー出力へ出して失敗の終了コードにするのは、引数を解析できなかったときも含めて `理由をprintして失敗の終了コードを返す` の1か所である。
#![forbid(unsafe_code)]

// @purpose @external 開発中のビルドで、エンジンをエンジンの共有DLLから使うために、リンクを強いる宣言である。
// 使わない依存を rustc はリンクしないため、この1行が無いと共有DLLの側に寄らない。
#[cfg(feature = "試遊")]
use blitz_engine_shared as _;

#[path = "シーンビュー4つのgpu時間の計測def.rs"]
mod シーンビュー4つのgpu時間の計測def;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "再生の台本def.rs"]
mod 再生の台本def;
#[path = "描く回数def.rs"]
mod 描く回数def;
#[path = "描画の数def.rs"]
mod 描画の数def;
#[path = "描画の番号def.rs"]
mod 描画の番号def;
#[path = "画面の自動テストdef.rs"]
mod 画面の自動テストdef;
#[path = "起動の指定def.rs"]
mod 起動の指定def;

use std::fmt::Display;
use std::process::ExitCode;
use std::time::Instant;

use blitz_editor::起動の入口::{self, 開発用の起動の終わり方Result};
use シーンビュー4つのgpu時間の計測def::{シーンビュー4つのGPU時間の計測, シーンビュー4つのGPU時間の計測の計画};
use 画面の自動テストdef::画面の自動テスト;
use 起動の指定def::{再生の台本の起動の指定, 開発用の起動Kind};

fn main() -> ExitCode {
    let mut 引数 = std::env::args().skip(1).peekable();
    match 引数.peek().map(String::as_str).and_then(開発用の起動Kind::from最初の引数) {
        Some(開発用の起動Kind::シーンビュー4つのGPU時間の計測) => シーンビュー4つのgpu時間を計測する(引数.skip(1)),
        Some(開発用の起動Kind::画面の自動テスト) => 画面を自動テストする(引数.skip(1)),
        Some(開発用の起動Kind::再生の台本) => 再生の台本を実行する(引数.skip(1)),
        None => 起動の入口::起動の引数に従って実行して終了コードを返す(引数),
    }
}

// @explain 計測を表す引数の後を解析し、計測フォルダーと既定の計画でシーンビュー4つのGPU時間の計測を本体の入口へ渡して動かす。
fn シーンビュー4つのgpu時間を計測する(残りの引数: impl Iterator<Item = String>) -> ExitCode {
    let フォルダー = match 起動の指定def::try_parse計測の語の後の引数(残りの引数) {
        Ok(フォルダー) => フォルダー,
        Err(理由) => return 理由をprintして失敗の終了コードを返す(&理由),
    };
    let 計画 = シーンビュー4つのGPU時間の計測の計画::default();
    let 条件 = 計画.to開発用の起動の条件(&フォルダー);
    let 計測 = シーンビュー4つのGPU時間の計測::from計画(計画);
    開発用の起動の報告をprintして終了コードを返す(起動の入口::開発用の起動を実行する(条件, Box::new(計測)), "GPU時間の計測を終える前にウインドウが閉じられた")
}

// @explain @contract 画面の自動テストを表す引数の後を解析し、通しの自動テストフォルダーと計画で画面の自動テストを本体の入口へ渡して動かす。起動の時刻は、本体の入口へ渡す直前に読む。
fn 画面を自動テストする(残りの引数: impl Iterator<Item = String>) -> ExitCode {
    let 指定 = match 起動の指定def::try_parse画面の自動テストの語の後の引数(残りの引数) {
        Ok(指定) => 指定,
        Err(理由) => return 理由をprintして失敗の終了コードを返す(&理由),
    };
    let 自動テスト = 画面の自動テスト::from計画(指定.計画(), Instant::now());
    開発用の起動の報告をprintして終了コードを返す(起動の入口::開発用の起動を実行する(指定.to開発用の起動の条件(), Box::new(自動テスト)), "画面の自動テストを終える前にウインドウが閉じられた")
}

// @explain 再生の台本の語の後の引数を解析し、指定されたプロジェクトのフォルダーとシーンのファイルを条件にして、再生の台本の進みを本体の入口へ渡して動かす。
fn 再生の台本を実行する(残りの引数: impl Iterator<Item = String>) -> ExitCode {
    let 指定 = match 再生の台本の起動の指定::try_from語の後の引数(残りの引数) {
        Ok(指定) => 指定,
        Err(理由) => return 理由をprintして失敗の終了コードを返す(&理由),
    };
    let 条件 = 指定.to開発用の起動の条件();
    let 進み = 指定.into台本().into進み();
    開発用の起動の報告をprintして終了コードを返す(起動の入口::開発用の起動を実行する(条件, Box::new(進み)), "再生の台本を終える前にウインドウが閉じられた")
}

// @explain 開発用の起動の終わり方Resultから、描き終えたなら報告の行を標準出力へ出力して合否を終了コードにし、閉じられたなら閉じられたときのメッセージを、失敗したなら理由を標準エラー出力へ出力して失敗の終了コードにする。
fn 開発用の起動の報告をprintして終了コードを返す(終わり方: 開発用の起動の終わり方Result, 閉じられたときのメッセージ: &str) -> ExitCode {
    match 終わり方 {
        開発用の起動の終わり方Result::描き終えた { 結果, 検証層の指摘件数 } => {
            for 行 in 結果.報告の行(検証層の指摘件数) {
                println!("{行}");
            }
            if 結果.合格したか(検証層の指摘件数) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        開発用の起動の終わり方Result::閉じられた => 理由をprintして失敗の終了コードを返す(&閉じられたときのメッセージ),
        開発用の起動の終わり方Result::失敗した(理由) => 理由をprintして失敗の終了コードを返す(&理由),
    }
}

// @explain 起動引数を解析できなかった理由か、開発用の起動が描き終えずに終わった理由を、標準エラー出力へ1行出力して失敗の終了コードにする。
fn 理由をprintして失敗の終了コードを返す(理由: &dyn Display) -> ExitCode {
    eprintln!("{理由}");
    ExitCode::FAILURE
}
