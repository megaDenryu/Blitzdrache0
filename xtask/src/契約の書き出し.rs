//! @explain @coupled `contract-export` コマンド: Rust側の型からTypeScriptの契約ファイルを生成し直す。`browser-contract-export` コマンド: そのうちブラウザ側(`editor_browser`)の型だけを生成し直す。
//!
//! 2種類のクレートを扱う。1つは editor_server であり、自分の `contract_export` ビンが `editor_web/src/生成` の下のファイルへ直接書く。鮮度検査は editor_server のテストが担う。
//! もう1つは型を生成するクレートの一覧(`契約の書き出し/型を生成するクレート.rs`)であり、各クレートのビンが標準出力へ出した本文を、xtask が `editor_browser/src/生成/` の下のファイルへ書く。
//! `editor_browser/src/生成/` の下のファイルはコミットしない生成物であり、コード健康診断の段「ブラウザ側の型の書き出し」と、ブラウザ側をビルドする入口(`editor-browser`・`installer`)が、ブラウザ側の型を使う手順の前に書き直す。

#[path = "契約の書き出し/型を生成するクレート.rs"]
pub(crate) mod 型を生成するクレート;

use std::process::{Command, ExitCode};

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;
use 型を生成するクレート::型を生成するクレートの一覧;

/// @contract 契約を書き出すクレート名の一覧。いずれも`typescript`フィーチャの`contract_export`ビンを持つ。
const 契約を持つクレート一覧: [&str; 1] = ["editor_server"];

pub fn try_write型契約() -> Result<(), String> {
    let リポジトリ = リポジトリの中の木を組み立てる();
    for クレート名 in 契約を持つクレート一覧 {
        println!("== 契約書き出し: {クレート名} ==");
        let 終了状態 = Command::new("cargo")
            .args(["run", "-p", クレート名, "--features", "typescript", "--bin", "contract_export"])
            .current_dir(リポジトリ.このディレクトリ().外部の道具へ渡すパス())
            .status()
            .map_err(|原因| format!("{クレート名}の契約書き出しコマンドの起動に失敗した: {原因}"))?;
        if !終了状態.success() {
            return Err(format!("{クレート名}の契約書き出しコマンドが失敗した"));
        }
    }
    try_writeブラウザ側の型()
}

/// @explain 型を生成するクレートの型を、`editor_browser/src/生成/` の下のファイルへ書く。editor_server と editor_web の側は触らない。
pub(crate) fn try_writeブラウザ側の型() -> Result<(), String> {
    let リポジトリ = リポジトリの中の木を組み立てる();
    for クレート in &型を生成するクレートの一覧 {
        println!("== 型の書き出し: {} ==", クレート.クレートの名前());
        let 本文 = クレート.try_本文を出させる(リポジトリ.このディレクトリ()).map_err(|失敗| 失敗.to_string())?;
        let 生成物 = クレート.try_生成物のパス(&リポジトリ).map_err(|失敗| 失敗.to_string())?;
        生成物.try_親のディレクトリを作って一時ファイル経由で書き込む(本文.as_bytes()).map_err(|原因| format!("{生成物} へ書けなかった: {原因}"))?;
        println!("{生成物}");
    }
    Ok(())
}

pub fn ブラウザ側の型を書き出す() -> ExitCode {
    match try_writeブラウザ側の型() {
        Ok(()) => {
            println!("[xtask] browser-contract-export: 成功(書いたファイル{}件)", 型を生成するクレートの一覧.len());
            ExitCode::SUCCESS
        }
        Err(失敗) => {
            eprintln!("[xtask] browser-contract-export: {失敗}");
            ExitCode::FAILURE
        }
    }
}
