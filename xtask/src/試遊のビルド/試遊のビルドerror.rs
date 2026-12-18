//! @explain @rejected 試遊のビルドError: `cargo xtask playtest-build` が失敗した理由。環境・外部の道具・取り込みの確認・フォルダーへの配置・場所巡りの世界をベイクする工程のどれで失敗したかを、選択肢で表す。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。工程のエラーは、工程ごとの型付きエラーを`From`で包む。

use std::fmt;

use super::フォルダーへの配置error::フォルダーへの配置Error;
use super::取り込みの確認error::取り込みの確認Error;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;

#[derive(Debug)]
pub(crate) enum 試遊のビルドError {
    環境変数が残っている {
        名前list: Vec<&'static str>,
    },
    外部の道具(外部の道具の呼び出しError),
    取り込み(取り込みの確認Error),
    フォルダーへの配置(フォルダーへの配置Error),
    材料のソースルートの書き込み失敗(blitz_dev_build_record::材料のソースルートのwriteError),
    /// @explain @coupled 場所巡りの世界の実行時形式をベイクできなかった。ベイク処理が失敗の理由を標準エラー出力へ出している。
    見た目の一式を作れなかった(crate::見た目の配布データの組み立て::見た目の配布データの組み立てError),
    場所巡りの世界をベイクできなかった,
}

impl std::error::Error for 試遊のビルドError {}

impl fmt::Display for 試遊のビルドError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::環境変数が残っている { 名前list } => {
                write!(
                    書き手,
                    "環境変数 {} が残っている。開発中のビルドでは rustc の指定を内部で決め、出力先をリポジトリの既定の出力の木に置くため、外してからもう一度実行する(CARGO_TARGET_DIR は、既定の出力の木と同じ場所を絶対パスで指すなら残してよい。相対パスは断る)",
                    名前list.join("・")
                )
            }
            Self::外部の道具(理由) => write!(書き手, "{理由}"),
            Self::取り込み(理由) => write!(書き手, "{理由}"),
            Self::フォルダーへの配置(理由) => write!(書き手, "{理由}"),
            Self::材料のソースルートの書き込み失敗(理由) => write!(書き手, "{理由}。リポジトリのルートで cargo xtask playtest-build を走らせ直す"),
            Self::見た目の一式を作れなかった(理由) => write!(書き手, "建物と動物の見た目の配布データを作れなかった: {理由}"),
            Self::場所巡りの世界をベイクできなかった => write!(書き手, "場所巡りの世界の実行時形式をベイクできなかった(理由は上に出したベイク処理の失敗の行)"),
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

impl From<フォルダーへの配置Error> for 試遊のビルドError {
    fn from(理由: フォルダーへの配置Error) -> Self {
        Self::フォルダーへの配置(理由)
    }
}
