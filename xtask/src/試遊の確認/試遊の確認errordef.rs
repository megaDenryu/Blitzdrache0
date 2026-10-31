//! 試遊の確認Error: `cargo xtask playtest-check` が失敗した理由。開発中のビルド・子の探索パスの用意・置き場のエディターの起動と終わり方・記録と合わないコピーの用意のどれで失敗したかを、選択肢で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::env::JoinPathsError;
use std::fmt;

use blitz_file::{ルートの生成Error, 絶対ファイルパス};

use super::エディターの終了def::エディターの終了;
use crate::試遊のビルド::{置き場のコピーError, 試遊のビルドError};

#[derive(Debug)]
pub(crate) enum 試遊の確認Error {
    ビルド(試遊のビルドError),
    システムのルートが分からない { 環境変数: &'static str },
    システムのディレクトリを決められなかった(ルートの生成Error),
    探索パスを繋げなかった(JoinPathsError),
    エディターを起動できなかった { エディター: 絶対ファイルパス, エラー: std::io::Error },
    終了が想定と違う { 場面: &'static str, 期待: エディターの終了, 実際: エディターの終了 },
    置き場のコピー(置き場のコピーError),
}

impl std::error::Error for 試遊の確認Error {}

impl fmt::Display for 試遊の確認Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ビルド(理由) => write!(書き手, "{理由}"),
            Self::システムのルートが分からない { 環境変数 } => write!(書き手, "環境変数 {環境変数} が無く、子のエディターへ渡す PATH のシステムのディレクトリを決められない"),
            Self::システムのディレクトリを決められなかった(理由) => write!(書き手, "子のエディターへ渡す PATH のシステムのディレクトリを決められなかった: {理由}"),
            Self::探索パスを繋げなかった(理由) => write!(書き手, "子のエディターへ渡す PATH を繋げなかった: {理由}"),
            Self::エディターを起動できなかった { エディター, エラー } => write!(書き手, "置き場のエディター {エディター} を起動できなかった: {エラー}"),
            Self::終了が想定と違う { 場面, 期待, 実際 } => write!(書き手, "{場面}: エディターの終わり方が想定と違う(期待: {期待}、実際: {実際})"),
            Self::置き場のコピー(理由) => write!(書き手, "{理由}"),
        }
    }
}

impl From<試遊のビルドError> for 試遊の確認Error {
    fn from(理由: 試遊のビルドError) -> Self {
        Self::ビルド(理由)
    }
}

impl From<置き場のコピーError> for 試遊の確認Error {
    fn from(理由: 置き場のコピーError) -> Self {
        Self::置き場のコピー(理由)
    }
}
