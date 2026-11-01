//! 試遊のビルドError: `cargo xtask playtest-build` が失敗した理由。環境・外部の道具・取り込みの確認・置き場への配置・場所巡りの世界を焼く工程のどれで失敗したかを、選択肢で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。工程のエラーは、工程ごとの型付きエラーを`From`で包む。

use std::fmt;

use super::取り込みの確認errordef::取り込みの確認Error;
use super::外部の道具の呼び出しerrordef::外部の道具の呼び出しError;
use super::置き場への配置errordef::置き場への配置Error;

#[derive(Debug)]
pub(crate) enum 試遊のビルドError {
    環境変数が残っている {
        名前list: Vec<&'static str>,
    },
    外部の道具(外部の道具の呼び出しError),
    取り込み(取り込みの確認Error),
    置き場への配置(置き場への配置Error),
    材料のソースルートを記せなかった {
        ファイル: blitz_file::絶対ファイルパス,
        原因: std::io::Error,
    },
    /// 場所巡りの世界の実行時形式を焼けなかった。焼く処理が失敗の理由を標準エラー出力へ出している。
    場所巡りの世界を焼けなかった,
}

impl std::error::Error for 試遊のビルドError {}

impl fmt::Display for 試遊のビルドError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::環境変数が残っている { 名前list } => {
                write!(書き手, "環境変数 {} が残っている。開発中のビルドは rustc の指定と出力先を自分で決めるため、外してからもう一度走らせる", 名前list.join("・"))
            }
            Self::外部の道具(理由) => write!(書き手, "{理由}"),
            Self::取り込み(理由) => write!(書き手, "{理由}"),
            Self::置き場への配置(理由) => write!(書き手, "{理由}"),
            Self::材料のソースルートを記せなかった { ファイル, 原因 } => write!(書き手, "材料のソースルートを {ファイル} に記せなかった: {原因}。リポジトリのルートで cargo xtask playtest-build を走らせ直す"),
            Self::場所巡りの世界を焼けなかった => write!(書き手, "場所巡りの世界の実行時形式を焼けなかった(理由は上に出した焼く処理の失敗の行)"),
        }
    }
}

impl From<外部の道具の呼び出しError> for 試遊のビルドError {
    fn from(理由: 外部の道具の呼び出しError) -> Self {
        Self::外部の道具(理由)
    }
}

impl From<取り込みの確認Error> for 試遊のビルドError {
    fn from(理由: 取り込みの確認Error) -> Self {
        Self::取り込み(理由)
    }
}

impl From<置き場への配置Error> for 試遊のビルドError {
    fn from(理由: 置き場への配置Error) -> Self {
        Self::置き場への配置(理由)
    }
}
