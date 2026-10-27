//! 地の文と台詞のブロックが持つ文。

/// 文とは、地の文と台詞のブロックが持つ、読者へ見せる文章のことである。空でもよく、機械の検証を求めない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 文 {
    文字列: String,
}

impl 文 {
    /// 文字列から文を作る。
    pub fn new(文字列: String) -> Self {
        Self {
            文字列
        }
    }

    /// 文の文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }

    /// 文の長さを、文字(Unicode のスカラー値)の数で数えた値。`文の中の位置` と同じ数え方である。
    pub fn 文字数(&self) -> usize {
        self.文字列.chars().count()
    }
}
