//! 経過観察の記録の表の1行を読めなかった理由。読めなかった行は違反として記録のファイルと行番号を指し、検査は止めない。
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum 記録の行の読み取りError {
    列の数が合わない { 期待: usize, 実際: usize },
    数として読めない { 列: &'static str, 欄: String },
    区分が決まった値でない { 欄: String },
    宣言の種類が決まった値でない { 欄: String },
    記録が重なる { 先: String },
}

impl std::error::Error for 記録の行の読み取りError {}

impl fmt::Display for 記録の行の読み取りError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::列の数が合わない { 期待, 実際 } => write!(f, "表の列の数が合わない(期待{期待}列・実際{実際}列)。理由の文に縦棒を書いていないか確かめる"),
            Self::数として読めない { 列, 欄 } => write!(f, "「{列}」の欄「{欄}」を数として読めない"),
            Self::区分が決まった値でない { 欄 } => write!(f, "区分の欄「{欄}」が決まった値でない(段で判定する か 宣言的データリテラル)"),
            Self::宣言の種類が決まった値でない { 欄 } => write!(f, "宣言の種類の欄「{欄}」が決まった値でない(構造体 か 列挙)"),
            Self::記録が重なる { 先 } => write!(f, "{先} の記録が重なっている(2つ目の記録は使わない)"),
        }
    }
}
