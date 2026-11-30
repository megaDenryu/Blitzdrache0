//! `ui-catalog` コマンド: UI のカタログ(SengenEgui の部品の種類と状態を、エディターのデザイン(標準とミュシャ風)で描き、デザインを切り替えて1つずつ見せる、エディターとは別の開発の実行ファイル)を、cargo で組んで起こす入口。
//!
//! 起こすのは UI のカタログのクレートだけであり、エディターの実行ファイルは組まない。インストーラーはエディターの実行ファイルのクレートだけを組むため、カタログは配る物に入らない。
//! デバッグ版を cargo に構築させて起こす。GPU とウィンドウを使い、ウィンドウを閉じるまで待つ。
//! 参照: `_doc/設計/UIのカタログの実装の設計.md` の判断8。

use std::process::{Command, ExitCode};

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

/// UI のカタログの実行ファイルのクレートの名前(仮の名前。裁定待ちの語)。cargo は実行ファイルにパッケージ名と同じ名前を付ける。
/// インストーラーの組み立てのパッケージ名の型は、配る物を組む部品であり、開発の道具であるこの入口は借りない。
const UIのカタログのクレート名: &str = "blitz_editor_ui_catalog";

pub(crate) fn uiのカタログを起動する() -> ExitCode {
    let リポジトリ = リポジトリの中の木を組み立てる();
    println!("> cargo run --package {UIのカタログのクレート名}");
    let 終了状態 = Command::new("cargo")
        .current_dir(リポジトリ.このディレクトリ().外部の道具へ渡すパス())
        .args(["run", "--package"])
        .arg(UIのカタログのクレート名)
        .status();
    match 終了状態 {
        Ok(状態) if 状態.success() => ExitCode::SUCCESS,
        Ok(状態) => {
            eprintln!("[xtask] ui-catalog失敗: UIのカタログが異常終了した({状態})");
            ExitCode::FAILURE
        }
        Err(誤り) => {
            eprintln!("[xtask] ui-catalog失敗: cargo を起こせなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}
