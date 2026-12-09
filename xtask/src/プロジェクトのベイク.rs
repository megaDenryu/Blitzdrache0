//! `bake-project` コマンド: プロジェクトのフォルダーの世界のファイルと人物のフォルダーを、エディターの再生と同じ書き出しの関数で実行時アセットへベイクする。
//!
//! ベイクの本体は `blitz_chunk_editing_export` の example `プロジェクトのベイク` にある。xtask は、`compile-assets` と同じく、その example を子のプロセスとして起動する。
//! xtask を、書き出しのクレートとその依存(エディターの核・人物定義の核)に依存させないためである。
//! 子のプロセスは、利用者の作業ディレクトリのまま起動する。相対パスの引数は、example が利用者の作業ディレクトリを基準に絶対パスへ直す。
//! `--assets` が無ければ、xtask がリポジトリの `assets` を足して渡す。材料のソースルートの場所の宣言を、xtask の1か所(`リポジトリのパス`)に保つためである。
//! 終了コードは 0 がベイクできた、2 が引数の誤り、それ以外(ベイクの失敗・cargo のビルドの失敗・異常停止)は 1 にまとめる。

use std::process::{Command, ExitCode};

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

const ベイクのクレート: &str = "blitz_chunk_editing_export";
const ベイクの例: &str = "プロジェクトのベイク";

pub fn プロジェクトをベイクする(引数一覧: &[String]) -> ExitCode {
    let mut コマンド = Command::new("cargo");
    コマンド.args(["run", "-p", ベイクのクレート, "--example", ベイクの例, "--"]).args(引数一覧);
    if !引数一覧.iter().any(|引数| 引数 == "--assets") {
        let 材料 = リポジトリの中の木を組み立てる().ソースアセットフォルダー().このディレクトリ().clone();
        コマンド.arg("--assets").arg(材料.外部の道具へ渡すパス());
    }
    match コマンド.status() {
        Ok(状態) => match 状態.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(2) => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        },
        Err(誤り) => {
            eprintln!("[xtask] bake-project: {ベイクのクレート} の example {ベイクの例} を起動できなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}
