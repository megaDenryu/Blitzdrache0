//! 試遊の確認Error: `cargo xtask playtest-check` が失敗した理由。開発中のビルド・置き場のエディターの起動と終わり方・記録と合わせない写しの用意のどれで失敗したかを、選択肢で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

use blitz_file::{ルートの生成Error, 名前の生成Error, 絶対ディレクトリパス, 絶対ファイルパス};

use super::エディターの終了def::エディターの終了;
use crate::試遊のビルド::試遊のビルドError;

#[derive(Debug)]
pub(crate) enum 試遊の確認Error {
    ビルド(試遊のビルドError),
    エディターを起こせなかった { エディター: 絶対ファイルパス, 誤り: std::io::Error },
    終了が想定と違う { 場面: &'static str, 期待: エディターの終了, 実際: エディターの終了 },
    一時ディレクトリを決められなかった(ルートの生成Error),
    名前にできない { 名前: String, 理由: 名前の生成Error },
    置き場を写せなかった { 写し先: 絶対ディレクトリパス, 誤り: std::io::Error },
    ゲームのDLLを書き換えられなかった { ファイル: 絶対ファイルパス, 誤り: std::io::Error },
}

impl std::error::Error for 試遊の確認Error {}

impl fmt::Display for 試遊の確認Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ビルド(理由) => write!(書き手, "{理由}"),
            Self::エディターを起こせなかった { エディター, 誤り } => write!(書き手, "置き場のエディター {エディター} を起こせなかった: {誤り}"),
            Self::終了が想定と違う { 場面, 期待, 実際 } => write!(書き手, "{場面}: エディターの終わり方が想定と違う(期待: {期待}、実際: {実際})"),
            Self::一時ディレクトリを決められなかった(理由) => write!(書き手, "置き場の写しを置く一時ディレクトリを決められなかった: {理由}"),
            Self::名前にできない { 名前, 理由 } => write!(書き手, "{名前} を置き場の写しのディレクトリ名かファイル名にできない: {理由}"),
            Self::置き場を写せなかった { 写し先, 誤り } => write!(書き手, "置き場を {写し先} へ写せなかった: {誤り}"),
            Self::ゲームのDLLを書き換えられなかった { ファイル, 誤り } => write!(書き手, "写しのゲームのDLL {ファイル} の末尾へ1バイト足せなかった: {誤り}"),
        }
    }
}

impl From<試遊のビルドError> for 試遊の確認Error {
    fn from(理由: 試遊のビルドError) -> Self {
        Self::ビルド(理由)
    }
}
