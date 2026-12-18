//! @explain @contract 表記の読み取り: ビルドの記録の文字列から、ビルドの記録を作る処理。
//!
//! 入力は文字列全体、出力はビルドの記録か、行番号つきの型付きのエラーである。ビルドの記録の型は、この処理の中身を知らずに呼べる。
//! バージョンが異なる文字列と形が壊れた文字列は、どちらも読み込みを断る。

use super::super::ビルドの記録のparse_error::ビルドの記録のparseError;
use super::super::ファイルの記載def::ファイルの記載;
use super::{バージョンの行, ビルドの記録};

impl ビルドの記録 {
    /// @explain @contract ビルドの記録の文字列から作る。バージョンの行が違うか、行の形が壊れているか、5つの役割がそろわなければ、型付きのエラーで断る。
    pub fn try_parse表記(表記: &str) -> Result<Self, ビルドの記録のparseError> {
        let mut 各行 = 表記.lines();
        match 各行.next() {
            None => return Err(ビルドの記録のparseError::バージョンの行が無い),
            Some(行) if 行 != バージョンの行 => {
                return Err(ビルドの記録のparseError::版が違う {
                    見つかった行: 行.to_owned(),
                    読める行: バージョンの行.to_owned(),
                });
            }
            Some(_) => {}
        }
        let mut 記載list = Vec::new();
        for (添字, 行) in 各行.enumerate() {
            記載list.push(ファイルの記載::try_parse行(添字 + 2, 行)?);
        }
        Self::try_from記載list(記載list).map_err(|理由| ビルドの記録のparseError::役割がそろわない { 理由 })
    }
}
