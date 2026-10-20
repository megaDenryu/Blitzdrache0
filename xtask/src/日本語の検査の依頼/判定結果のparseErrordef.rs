//! 判定結果のparseError: Gemini が書いた結果の本文を判定結果として読めなかった理由と、その人が読む文。
//! 読む工程(`判定結果def.rs`)から分けるのは、こちらが持つのは失敗の選択肢と `Display` の実装(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の1号のトレイト実装の分離)だからである。

use std::fmt;

/// 結果の本文を判定結果として読めなかった理由。
#[derive(Debug)]
pub(crate) enum 判定結果のparseError {
    JSONとして読めない { 理由: String },
    最上位がオブジェクトでない,
    指摘の並びが無い,
    指摘がオブジェクトでない { 何件目か: usize },
}

impl fmt::Display for 判定結果のparseError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JSONとして読めない { 理由 } => write!(書き先, "結果のファイルを JSON として読めない({理由})"),
            Self::最上位がオブジェクトでない => write!(書き先, "結果の JSON の一番外側がオブジェクトでない"),
            Self::指摘の並びが無い => write!(書き先, "結果の JSON に `指摘` の並びが無い"),
            Self::指摘がオブジェクトでない { 何件目か } => write!(書き先, "結果の JSON の `指摘` の{何件目か}件目がオブジェクトでない"),
        }
    }
}
