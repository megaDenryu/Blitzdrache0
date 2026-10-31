//! 表記の読み取り: ビルドの記録の文字から、ビルドの記録を作る処理。
//!
//! 入力は文字全体、出力はビルドの記録か、行番号つきの型付きの誤りである。ビルドの記録の型は、この処理の中身を知らずに呼べる。
//! 版が違う文字と形が壊れた文字は、どちらも読み込みを断る。

use blitz_file::ファイル名;

use super::super::ビルドの記録のparseerrordef::ビルドの記録のparseError;
use super::super::ファイルの記載def::ファイルの記載;
use super::super::内容の識別値def::内容の識別値;
use super::super::記録するファイルの役割def::記録するファイルの役割Kind;
use super::{ビルドの記録, 版の行};

impl ビルドの記録 {
    /// ビルドの記録の文字から作る。版の行が違うか、行の形が壊れているか、4つの役割がそろわなければ、型付きの誤りで断る。
    pub fn try_parse表記(表記: &str) -> Result<Self, ビルドの記録のparseError> {
        let mut 行の並び = 表記.lines();
        match 行の並び.next() {
            None => return Err(ビルドの記録のparseError::版の行が無い),
            Some(行) if 行 != 版の行 => {
                return Err(ビルドの記録のparseError::版が違う {
                    見つかった行: 行.to_owned(),
                    読める行: 版の行.to_owned(),
                });
            }
            Some(_) => {}
        }
        let mut 記載list = Vec::new();
        for (添字, 行) in 行の並び.enumerate() {
            記載list.push(try_parse役割の行(添字 + 2, 行)?);
        }
        Self::try_from記載list(記載list).map_err(|理由| ビルドの記録のparseError::組み立てられない { 理由 })
    }
}

fn try_parse役割の行(行番号: usize, 行: &str) -> Result<ファイルの記載, ビルドの記録のparseError> {
    let 項目list: Vec<&str> = 行.split('\t').collect();
    let [見出し, ファイル名の文字, 識別値の文字] = 項目list[..] else {
        return Err(ビルドの記録のparseError::項目の数が違う { 行番号, 項目の数: 項目list.len() });
    };
    let 役割 = 記録するファイルの役割Kind::parse見出し(見出し).ok_or_else(|| ビルドの記録のparseError::知らない役割 { 行番号, 見出し: 見出し.to_owned() })?;
    let 読み取った名前 = ファイル名::try_new(ファイル名の文字.to_owned()).map_err(|理由| ビルドの記録のparseError::ファイル名が不正 {
        行番号,
        文字: ファイル名の文字.to_owned(),
        理由,
    })?;
    let 識別値 = 内容の識別値::parse表記(識別値の文字).ok_or_else(|| ビルドの記録のparseError::識別値が不正 {
        行番号, 文字: 識別値の文字.to_owned()
    })?;
    Ok(ファイルの記載::new(役割, 読み取った名前, 識別値))
}
