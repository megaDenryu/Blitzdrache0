//! @explain @contract @purpose @rejected 経過観察の記録の表を読めなかった理由。読めなかった行と表は違反として記録のファイルを指し、検査は止めない。
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum 記録の行のparseError {
    列の数が合わない { 期待: usize, 実際: usize },
    数として読めない { 列: &'static str, 欄: String },
    区分が決まった値でない { 欄: String },
    宣言の種類が決まった値でない { 欄: String },
    理由が空,
    記録が重なる { 先: String },
}

/// @explain 見出しの下の表の形が、記録を読める形でない理由。
#[derive(Debug, PartialEq, Eq)]
pub enum 記録の表のparseError {
    見出しが無い { 見出し: String },
    欄の名前の行が無い { 見出し: String },
    欄の名前の行が違う { 行番号: usize, 期待: String, 実際: String },
    区切りの行が無い { 行番号: usize },
}

impl 記録の表のparseError {
    /// @explain @contract 違反が指す行。見出しか表そのものが無いときは、指す行が無い。
    pub const fn 行番号(&self) -> Option<usize> {
        match self {
            Self::見出しが無い { .. } | Self::欄の名前の行が無い { .. } => None,
            Self::欄の名前の行が違う { 行番号, .. } | Self::区切りの行が無い { 行番号 } => Some(*行番号),
        }
    }
}

impl std::error::Error for 記録の行のparseError {}

impl std::error::Error for 記録の表のparseError {}

impl fmt::Display for 記録の行のparseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::列の数が合わない { 期待, 実際 } => write!(f, "表の列の数が合わない(期待{期待}列・実際{実際}列)。理由の文に縦棒を書いていないか確かめる"),
            Self::数として読めない { 列, 欄 } => write!(f, "「{列}」の欄「{欄}」を数として読めない"),
            Self::区分が決まった値でない { 欄 } => write!(f, "区分の欄「{欄}」が決まった値でない(判定の対象 か 宣言的データリテラル)"),
            Self::宣言の種類が決まった値でない { 欄 } => write!(f, "宣言の種類の欄「{欄}」が決まった値でない(構造体 か 列挙)"),
            Self::理由が空 => write!(f, "理由の欄が空である(理由は、問題が無いと判断した根拠を残す必須の中身)"),
            Self::記録が重なる { 先 } => write!(f, "{先} の記録が重なっている(2つ目の記録は使わない)"),
        }
    }
}

impl fmt::Display for 記録の表のparseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::見出しが無い { 見出し } => write!(f, "見出し「## {見出し}」が無く、この表の記録を1件も読めなかった"),
            Self::欄の名前の行が無い { 見出し } => write!(f, "見出し「## {見出し}」の下に表の行が無く、欄の名前の行を読めなかった"),
            Self::欄の名前の行が違う { 期待, 実際, .. } => write!(f, "欄の名前の行が設計の列の名前と順に一致しない(期待「{期待}」・実際「{実際}」)"),
            Self::区切りの行が無い { .. } => write!(f, "欄の名前の行の次の行が区切りの行(|---|---|…)でない"),
        }
    }
}
