//! @explain @contract @coupled `bake-project` コマンド: プロジェクトフォルダー内のシーンのファイルと人物のフォルダーを、エディターの再生と同じ書き出しの関数で実行時アセットへベイクする。
//!
//! ベイクの本体は `blitz_chunk_editing_export` の example `プロジェクトのベイク` にある。xtask は、`compile-assets` と同じく、その example を子プロセスとして起動する。
//! xtask が、書き出しクレートとその依存クレート(エディターの核・人物定義の核)に依存しないようにするためである。
//! 子プロセスは、利用者の作業ディレクトリのまま起動する。相対パスの引数は、example が利用者の作業ディレクトリを基準に絶対パスへ変換する。
//! 引数に `--assets` が無ければ、xtask がリポジトリの `assets` のパスを補って渡す。材料のソースルートの場所の宣言を、xtask の1か所(`リポジトリのパス`)に保つためである。
//! 終了コードは、0 がベイク成功、2 が引数の誤り、それ以外(ベイクの失敗・cargo のビルドの失敗・異常停止)は 1 にまとめる。

use std::process::{Command, ExitCode};

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

const ベイクのクレート名: &str = "blitz_chunk_editing_export";
const ベイクのプログラム名: &str = "プロジェクトのベイク";

pub fn プロジェクトをベイクする(引数list: &[String]) -> ExitCode {
    let mut コマンド = Command::new("cargo");
    コマンド.args(["run", "-p", ベイクのクレート名, "--example", ベイクのプログラム名, "--"]).args(引数list);
    if !引数list.iter().any(|引数| 引数 == "--assets") {
        let 材料ディレクトリ = リポジトリの中の木を組み立てる().ソースアセットフォルダー().このディレクトリ().clone();
        コマンド.arg("--assets").arg(材料ディレクトリ.外部の道具へ渡すパス());
    }
    match コマンド.status() {
        Ok(終了状態) => match 終了状態.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(2) => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        },
        Err(エラー) => {
            eprintln!("[xtask] bake-project: {ベイクのクレート名} の example {ベイクのプログラム名} を起動できなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}
