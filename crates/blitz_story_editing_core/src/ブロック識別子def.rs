//! @contract ブロックの識別子。物語帳の中でブロックを指す名前であり、空でない。重ならないことは物語帳の不変条件であり、この型は保証しない。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @contract ブロック識別子とは、物語帳の中でブロックを指す名前のことである。空でない。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ブロック識別子 {
    文字列: String,
}

impl M不変Data for ブロック識別子 {}
impl MValueObject for ブロック識別子 {}
impl MEntityIdentifier for ブロック識別子 {}

/// @explain ブロック識別子の生成Errorとは、ブロック識別子にする文字列が空だったときの失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("ブロックの識別子が空である")]
pub struct ブロック識別子の生成Error;

impl M不変Data for ブロック識別子の生成Error {}
impl MValueObject for ブロック識別子の生成Error {}

impl ブロック識別子 {
    /// @contract 文字列からブロック識別子を作る。空の文字列は断る。
    pub fn try_new(文字列: String) -> Result<Self, ブロック識別子の生成Error> {
        if 文字列.is_empty() {
            return Err(ブロック識別子の生成Error);
        }
        Ok(Self { 文字列 })
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
