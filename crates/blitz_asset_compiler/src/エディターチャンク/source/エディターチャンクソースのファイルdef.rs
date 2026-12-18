//! @explain @purpose 版付きエディターチャンクJSONのファイルという役割を持つパスの型。担当するのは、本文の読み取りと、
//! そのファイルの隣に置かれた素材への相対パスの解決と、この1つのファイルに紐づく失敗の組み立てである。
//!
//! 相対の名前の解決をこの型のメソッドへ閉じるのは、区切り文字や親ディレクトリへ遡る名前を弾く判定を、
//! 高さ格子と地表材質の重み格子の2箇所へ書き分けないためである。

use blitz_file::{ファイル名, 相対ディレクトリパス, 絶対ファイルパス};
use serde::Deserialize;

use crate::error::アセットのコンパイルError;
use crate::エディターチャンク::エディターチャンクソースの形式版;

pub(super) struct エディターチャンクソースのファイル<'パス> {
    ファイル: &'パス 絶対ファイルパス,
}

/// @explain 版の判別だけを先に読むための形。欄が増えても読み取りが壊れないよう、版以外の欄は無視する。
#[derive(Debug, Deserialize)]
struct 形式版の宣言 {
    形式版: u32,
}

impl<'パス> エディターチャンクソースのファイル<'パス> {
    pub(super) fn new(ファイル: &'パス 絶対ファイルパス) -> Self {
        Self { ファイル }
    }

    pub(super) fn try_本文を読む(&self) -> Result<String, アセットのコンパイルError> {
        self.ファイル.try_read文字列().map_err(|原因| self.to読み込み失敗のerror(原因.to_string()))
    }

    /// @explain 本文を版の型として解析する。失敗の文字列をこの1箇所へ集めるため、版ごとに書き分けない。
    pub(super) fn try_版の型として解析する<版の型: for<'本文> Deserialize<'本文>>(&self, 本文: &str) -> Result<版の型, アセットのコンパイルError> {
        serde_json::from_str(本文).map_err(|原因| self.to読み込み失敗のerror(format!("JSONが不正である: {原因}")))
    }

    /// @explain 本文が名乗る形式版が、読み書きする形式版と同じかを確かめる。欄の解析より先に見るのは、違う版を欄の不足として報告しないためである。
    pub(super) fn check形式版(&self, 本文: &str) -> Result<(), アセットのコンパイルError> {
        let 宣言: 形式版の宣言 = self.try_版の型として解析する(本文)?;
        if 宣言.形式版 == エディターチャンクソースの形式版 {
            return Ok(());
        }
        Err(self.to読み込み失敗のerror(format!("形式版{}には対応していない（対応バージョン: {エディターチャンクソースの形式版}）", 宣言.形式版)))
    }

    /// @explain @contract このファイルと同じディレクトリに並ぶ素材のファイル。区切り文字や親へ遡る名前は、
    /// ソースディレクトリの外を指す経路になるため型付きの失敗にする。
    pub(super) fn try_直下の相対パスを解決する(&self, 相対: &str) -> Result<絶対ファイルパス, アセットのコンパイルError> {
        let 名前 = ファイル名::try_new(相対.to_string()).map_err(|理由| self.to読み込み失敗のerror(format!("素材の名前が不正である: {相対}: {理由}")))?;
        Ok(self.ファイル.親のディレクトリ().相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(名前)))
    }

    pub(super) fn to読み込み失敗のerror(&self, 原因: String) -> アセットのコンパイルError {
        アセットのコンパイルError::エディターチャンクソース不正 { パス: self.ファイル.to_string(), 原因 }
    }
}
