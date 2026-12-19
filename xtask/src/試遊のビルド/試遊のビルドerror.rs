//! @explain @rejected 試遊のビルドError: `cargo xtask playtest-build` が失敗した理由。引数・環境・宣言・共有DLLの依存の包含・外部の道具・取り込みの確認・フォルダーへの配置のどれで失敗したかを、選択肢で表す。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。工程のエラーは、工程ごとの型付きエラーを`From`で包む。

use std::fmt;

use blitz_file::ルートの生成Error;

use super::フォルダーへの配置error::フォルダーへの配置Error;
use super::共有DLLの依存の包含の確認error::共有DLLの依存の包含の確認Error;
use super::取り込みの確認error::取り込みの確認Error;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use super::試遊のビルドの宣言のread_error::試遊のビルドの宣言のreadError;

#[derive(Debug)]
pub(crate) enum 試遊のビルドError {
    引数を読めない { 引数list: Vec<String> },
    組むワークスペースのパスを決められない { 指定: String, 理由: ルートの生成Error },
    環境変数が残っている { 名前list: Vec<&'static str> },
    宣言(試遊のビルドの宣言のreadError),
    共有DLLの依存の包含(共有DLLの依存の包含の確認Error),
    外部の道具(外部の道具の呼び出しError),
    取り込み(取り込みの確認Error),
    フォルダーへの配置(フォルダーへの配置Error),
    材料のソースルートの書き込み失敗(blitz_dev_build_record::材料のソースルートのwriteError),
}

impl std::error::Error for 試遊のビルドError {}

impl fmt::Display for 試遊のビルドError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::引数を読めない { 引数list } => write!(書き手, "引数 {} を読めない。引数は、組むワークスペースのルートを指す `--workspace <パス>` だけである(省くとエンジン自身のワークスペースを組む)", 引数list.join(" ")),
            Self::組むワークスペースのパスを決められない { 指定, 理由 } => write!(書き手, "--workspace {指定} を絶対パスにできない: {理由}"),
            Self::環境変数が残っている { 名前list } => {
                write!(
                    書き手,
                    "環境変数 {} が残っている。開発中のビルドでは rustc の指定を内部で決めるため、外してからもう一度実行する",
                    名前list.join("・")
                )
            }
            Self::宣言(理由) => write!(書き手, "{理由}"),
            Self::共有DLLの依存の包含(理由) => write!(書き手, "{理由}"),
            Self::外部の道具(理由) => write!(書き手, "{理由}"),
            Self::取り込み(理由) => write!(書き手, "{理由}"),
            Self::フォルダーへの配置(理由) => write!(書き手, "{理由}"),
            Self::材料のソースルートの書き込み失敗(理由) => write!(書き手, "{理由}。cargo xtask playtest-build を走らせ直す"),
        }
    }
}

impl From<外部の道具の呼び出しError> for 試遊のビルドError {
    fn from(理由: 外部の道具の呼び出しError) -> Self {
        Self::外部の道具(理由)
    }
}

impl From<試遊のビルドの宣言のreadError> for 試遊のビルドError {
    fn from(理由: 試遊のビルドの宣言のreadError) -> Self {
        Self::宣言(理由)
    }
}

impl From<共有DLLの依存の包含の確認Error> for 試遊のビルドError {
    fn from(理由: 共有DLLの依存の包含の確認Error) -> Self {
        Self::共有DLLの依存の包含(理由)
    }
}

impl From<取り込みの確認Error> for 試遊のビルドError {
    fn from(理由: 取り込みの確認Error) -> Self {
        Self::取り込み(理由)
    }
}

impl From<フォルダーへの配置Error> for 試遊のビルドError {
    fn from(理由: フォルダーへの配置Error) -> Self {
        Self::フォルダーへの配置(理由)
    }
}
