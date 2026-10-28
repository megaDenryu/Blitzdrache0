//! 章の識別子。物語帳の中で章を指す名前であり、空でない。重ならないことは物語帳の不変条件であり、この型は保証しない。

/// 章識別子とは、物語帳の中で章を指す名前のことである。空でない。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 章識別子 {
    文字列: String,
}

/// 章識別子の生成Errorとは、章識別子にする文字列が空だったときの失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("章の識別子が空である")]
pub struct 章識別子の生成Error;

impl 章識別子 {
    /// 文字列から章識別子を作る。空の文字列は断る。
    pub fn try_new(文字列: String) -> Result<Self, 章識別子の生成Error> {
        if 文字列.is_empty() {
            return Err(章識別子の生成Error);
        }
        Ok(Self { 文字列 })
    }

    /// 識別子の文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
