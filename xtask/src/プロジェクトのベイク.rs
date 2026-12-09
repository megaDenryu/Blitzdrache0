//! `bake-project` コマンド: プロジェクトのフォルダーの世界のファイルと人物のフォルダーを、エディターの再生と同じ書き出しの関数で実行時アセットへベイクする。
//!
//! ベイクの本体は `blitz_chunk_editing_export` の example `プロジェクトのベイク` にあり、xtask は引数をそのまま渡して子のプロセスとして起こすだけである。
//! xtask を、書き出しのクレートとその依存(エディターの核・人物定義の核)に依存させないためである(`compile-assets` と同じ形)。
//! 終了コードは example のものをそのまま返す(0 ベイクできた・1 ベイクできなかった・2 引数の誤り)。

use std::process::{Command, ExitCode};

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

const ベイクのクレート: &str = "blitz_chunk_editing_export";
const ベイクのexample: &str = "プロジェクトのベイク";

pub fn プロジェクトをベイクする(引数一覧: &[String]) -> ExitCode {
    let リポジトリ = リポジトリの中の木を組み立てる();
    let 状態 = Command::new("cargo")
        .args(["run", "--quiet", "-p", ベイクのクレート, "--example", ベイクのexample, "--"])
        .args(引数一覧)
        .current_dir(リポジトリ.このディレクトリ().外部の道具へ渡すパス())
        .status();
    match 状態 {
        Ok(状態) => match 状態.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(コード) => ExitCode::from(u8::try_from(コード).unwrap_or(1)),
            None => ExitCode::FAILURE,
        },
        Err(誤り) => {
            eprintln!("[xtask] bake-project: {ベイクのクレート} の example {ベイクのexample} を起こせなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}
