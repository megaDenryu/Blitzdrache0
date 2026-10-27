//! 章の意図メモ。作者だけが読む注記であり、空でもよい。

/// 意図メモとは、章について作者だけが読む注記のことである。本文ではなく、読者へ見せる文章の一部にならない。空でもよく、機械の検証を求めない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 意図メモ {
    文字列: String,
}

impl 意図メモ {
    /// 文字列から意図メモを作る。
    pub fn new(文字列: String) -> Self {
        Self {
            文字列
        }
    }

    /// 意図メモの文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
