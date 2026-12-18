//! @explain 材料のソースルートのreadError: 開発中のビルドに記された材料のソースルートを読めなかった理由。

use std::fmt;

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};

/// @explain 材料のソースルートを開発中のビルドから読めなかった理由。どの理由も、出力先を組み直すと直る。
#[derive(Debug)]
pub enum 材料のソースルートのreadError {
    ファイルが無い(絶対ファイルパス),
    /// @explain ファイルをUTF-8の文字列として読めなかった。
    ファイルを読めなかった {
        ファイル: 絶対ファイルパス,
        原因: std::io::Error,
    },
    /// @explain 中身が絶対パス1行の形でない。
    中身が絶対パスでない(絶対ファイルパス),
    絶対パスを作れなかった(ルートの生成Error),
    指すディレクトリが無い(絶対ディレクトリパス),
}

impl fmt::Display for 材料のソースルートのreadError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 直し方 = "リポジトリのルートで cargo xtask playtest-build を走らせ直す";
        match self {
            Self::ファイルが無い(ファイル) => write!(書き手, "材料のソースルートのファイルが無い: {ファイル}。{直し方}"),
            Self::ファイルを読めなかった { ファイル, 原因 } => write!(書き手, "材料のソースルートのファイルを読めない: {ファイル}: {原因}。{直し方}"),
            Self::中身が絶対パスでない(ファイル) => write!(書き手, "材料のソースルートのファイルの中身が絶対パス1行でない: {ファイル}。{直し方}"),
            Self::絶対パスを作れなかった(原因) => write!(書き手, "材料のソースルートを絶対パスにできない: {原因}。{直し方}"),
            Self::指すディレクトリが無い(ディレクトリ) => write!(書き手, "材料のソースルートのディレクトリが無い: {ディレクトリ}。{直し方}"),
        }
    }
}

impl std::error::Error for 材料のソースルートのreadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ファイルを読めなかった { 原因, .. } => Some(原因),
            Self::絶対パスを作れなかった(原因) => Some(原因),
            _ => None,
        }
    }
}
