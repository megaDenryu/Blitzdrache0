//! @explain 地の文と台詞のブロックが持つ文。

use crate::文の中の位置;
use blitz_design::{MValueObject, M不変Data};

/// @explain 文とは、地の文と台詞のブロックが持つ、読者へ見せる文章のことである。空でもよく、機械の確認を求めない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 文 {
    文字列: String,
}

impl M不変Data for 文 {}
impl MValueObject for 文 {}

impl 文 {
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }

    /// @contract 文の長さを、文字(Unicode のスカラー値)の数で数えた値。`文の中の位置` と同じ数え方である。
    pub fn 文字数(&self) -> usize {
        self.文字列.chars().count()
    }

    // @explain 位置で2つの文に割る。位置が文の末尾と同じなら、後半は空の文になる。位置が文の長さを超えるなら割れない。
    pub(crate) fn 位置で割る(&self, 位置: 文の中の位置) -> Option<(文, 文)> {
        let 添字 = 位置.先頭から数えた文字数();
        let バイト位置 = match self.文字列.char_indices().nth(添字) {
            Some((バイト位置, _)) => バイト位置,
            None if 添字 == self.文字数() => self.文字列.len(),
            None => return None,
        };
        let (前半, 後半) = self.文字列.split_at(バイト位置);
        Some((文::new(前半.to_owned()), 文::new(後半.to_owned())))
    }

    // @explain この文の後ろへ、別の文を継ぎ足した文。
    #[must_use]
    pub(crate) fn with末尾へ継ぎ足した文(&self, 継ぎ足す文: &文) -> 文 {
        文::new(format!("{}{}", self.文字列, 継ぎ足す文.文字列))
    }
}
