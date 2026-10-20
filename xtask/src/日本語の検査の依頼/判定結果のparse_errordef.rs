//! 判定結果のparseError: Gemini が書いた結果の本文を判定結果として読めなかった理由と、その人が読む文。
//! 読む工程(`判定結果def.rs`)から分けるのは、こちらが持つのは失敗の選択肢と `Display` の実装(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の1号のトレイト実装の分離)だからである。

use std::fmt;

/// 結果の本文を判定結果として読めなかった理由。
#[derive(Debug)]
pub(crate) enum 判定結果のparseError {
    JSONとして読めない { 理由: String },
    雛形の形に合わない { 理由: String },
}

impl 判定結果のparseError {
    /// serde_json が返した誤りの文。Gemini に、どこをどう直すかを伝えるときにそのまま渡す。
    pub(crate) fn serdeの誤りの文(&self) -> &str {
        match self {
            Self::JSONとして読めない { 理由 } | Self::雛形の形に合わない { 理由 } => 理由,
        }
    }
}

impl fmt::Display for 判定結果のparseError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JSONとして読めない { 理由 } => write!(書き先, "結果のファイルを JSON として読めない({理由})"),
            Self::雛形の形に合わない { 理由 } => write!(書き先, "結果の JSON が依頼文の雛形の形に合わない({理由})"),
        }
    }
}
