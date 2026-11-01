//! 開発中のビルドに記された材料の絶対パスを読む境界。相対パスは絶対パスへ補わず、置き場を組み直すよう返す。

use std::io::ErrorKind;
use std::path::Path;

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};

/// 材料のソースルートを開発中のビルドから読めなかった理由。
#[derive(Debug, thiserror::Error)]
pub enum 材料のソースルートのreadError {
    /// パスを書いたファイルが無い。
    #[error("材料のソースルートのファイルが無い: {0}。リポジトリのルートで cargo xtask playtest-build を走らせ直す")]
    ファイルが無い(絶対ファイルパス),
    /// ファイルをUTF-8の文字列として読めなかった。
    #[error("材料のソースルートのファイルを読めない: {ファイル}: {原因}。リポジトリのルートで cargo xtask playtest-build を走らせ直す")]
    ファイルを読めなかった {
        /// 読もうとしたファイル。
        ファイル: 絶対ファイルパス,
        /// 読み取りの失敗。
        #[source]
        原因: std::io::Error,
    },
    /// 中身が絶対パス1行の形でない。
    #[error("材料のソースルートのファイルの中身が絶対パス1行でない: {0}。リポジトリのルートで cargo xtask playtest-build を走らせ直す")]
    中身が絶対パスでない(絶対ファイルパス),
    /// 絶対パスの型を作れなかった。
    #[error("材料のソースルートを絶対パスにできない: {0}。リポジトリのルートで cargo xtask playtest-build を走らせ直す")]
    絶対パスを作れなかった(#[source] ルートの生成Error),
    /// パスがディレクトリを指していない。
    #[error("材料のソースルートのディレクトリが無い: {0}。リポジトリのルートで cargo xtask playtest-build を走らせ直す")]
    指すディレクトリが無い(絶対ディレクトリパス),
}

pub(crate) fn try_材料のソースルートを読む(ファイル: &絶対ファイルパス) -> Result<絶対ディレクトリパス, 材料のソースルートのreadError> {
    let 本文 = ファイル.try_文字列として読む().map_err(|原因| match 原因.kind() {
        ErrorKind::NotFound => 材料のソースルートのreadError::ファイルが無い(ファイル.clone()),
        _ => 材料のソースルートのreadError::ファイルを読めなかった { ファイル: ファイル.clone(), 原因 },
    })?;
    let mut 行の並び = 本文.lines();
    let パスの表記 = 行の並び.next().filter(|表記| Path::new(表記).is_absolute());
    let Some(パスの表記) = パスの表記.filter(|_| 行の並び.next().is_none()) else {
        return Err(材料のソースルートのreadError::中身が絶対パスでない(ファイル.clone()));
    };
    let ディレクトリ = 絶対ディレクトリパス::try_from起動引数(パスの表記).map_err(材料のソースルートのreadError::絶対パスを作れなかった)?;
    if !ディレクトリ.在るか() {
        return Err(材料のソースルートのreadError::指すディレクトリが無い(ディレクトリ));
    }
    Ok(ディレクトリ)
}
