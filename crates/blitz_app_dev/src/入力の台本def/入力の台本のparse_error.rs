//! 入力の台本のparseError: 台本の文に読めない行があったことを、行番号と行と、書き方の案内で知らせるエラー。

use thiserror::Error;

use super::台本の文の書き方;

/// 入力の台本のparseErrorとは、台本の文のある行が「描画機会の番号 操作 キー」の形で読めなかったことである。
#[derive(Debug, Error)]
#[error("入力の台本の{行番号}行目を読めなかった: 「{行}」。{書き方}", 書き方 = 台本の文の書き方)]
pub(crate) struct 入力の台本のparseError {
    行番号: usize,
    行: String,
}

impl 入力の台本のparseError {
    /// 読めなかった行の行番号(1から数える)と、前後の空白を除いた行から作る。
    pub(super) fn from行番号と行(行番号: usize, 行: &str) -> Self {
        Self { 行番号, 行: 行.to_string() }
    }
}
