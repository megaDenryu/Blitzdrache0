//! @purpose @contract 建物の格子1件のファイル。配置と読み書きと形式版の判別をこの型へ閉じる。
//!
//! 版を先に読んでから版の型として解くのは、欄の構成が違う旧版のファイルを最新の型で解こうとして
//! 「欄が無い」という読みにくい失敗になるのを避けるためである。形は`エディターチャンク/source`に倣う。
//!
//! ファイル名の文字列をディレクトリ(`directory`)でなくここが持たないのは、ディレクトリが建物ごとのディレクトリを
//! 数え上げる責務も持ち、文字列が2つの導出に要るためである。文字列の正本はディレクトリにある。

use blitz_file::絶対ファイルパス;

use super::error::建物の格子のソースエラー;
use super::source::{建物の格子ソース, 建物の格子ソースの現在の形式版};
use super::格子由来の建物定義def::格子由来の建物定義;

/// @explain 形式版だけを先に読むための最小の形。
#[derive(serde::Deserialize)]
struct 形式版の名乗り {
    形式版: u32,
}

pub struct 建物の格子のファイル {
    ファイル: 絶対ファイルパス,
}

impl 建物の格子のファイル {
    pub(super) fn new(ファイル: 絶対ファイルパス) -> Self {
        Self { ファイル }
    }

    pub fn ファイル(&self) -> &絶対ファイルパス {
        &self.ファイル
    }

    pub fn 在るか(&self) -> bool {
        self.ファイル.在るか()
    }

    /// @explain 版を判別してから最新の型として解き、ベイ格子まで通す。
    pub fn try_読んで解く(&self) -> Result<格子由来の建物定義, 建物の格子のソースエラー> {
        let ソース = self.try_読んで最新の形にする()?;
        ソース.try_格子由来の建物定義へ解く()
    }

    pub fn try_読んで最新の形にする(&self) -> Result<建物の格子ソース, 建物の格子のソースエラー> {
        let 本文 = self.ファイル.try_read文字列().map_err(|原因| 建物の格子のソースエラー::ファイルを読めない { パス: self.パスの文字列(), 原因 })?;
        let 名乗り: 形式版の名乗り = serde_json::from_str(&本文).map_err(|原因| self.calc解釈できないerror(原因))?;
        match 名乗り.形式版 {
            1 => serde_json::from_str(&本文).map_err(|原因| self.calc解釈できないerror(原因)),
            未対応 => Err(建物の格子のソースエラー::形式のバージョンに対応していない {
                パス: self.パスの文字列(),
                バージョン: 未対応,
                対応上限: 建物の格子ソースの現在の形式版,
            }),
        }
    }

    /// @explain @coupled 一時ファイル経由で書き込む。整形して改行で終える形は建物外形カタログと同じである。
    pub fn try_write建物の格子ソース(&self, ソース: &建物の格子ソース) -> Result<(), 建物の格子のソースエラー> {
        let 建物定義 = ソース.建物定義ID.文字列().to_string();
        let mut バイト列 = serde_json::to_vec_pretty(ソース).map_err(|原因| 建物の格子のソースエラー::Jsonを組み立てられない { 建物定義: 建物定義.clone(), 原因 })?;
        バイト列.push(b'\n');
        self.ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(&バイト列).map_err(|原因| self.calc書き出せないerror(&建物定義, 原因))
    }

    fn パスの文字列(&self) -> String {
        self.ファイル.to_string()
    }

    fn calc解釈できないerror(&self, 原因: serde_json::Error) -> 建物の格子のソースエラー {
        建物の格子のソースエラー::Jsonを解釈できない { パス: self.パスの文字列(), 原因 }
    }

    fn calc書き出せないerror(&self, 建物定義: &str, 原因: std::io::Error) -> 建物の格子のソースエラー {
        建物の格子のソースエラー::書き出せない {
            建物定義: 建物定義.to_string(), 原因
        }
    }
}
