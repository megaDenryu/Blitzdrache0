//! @explain @contract @coupled 登場人物の識別子。物語帳の中で登場人物を指す名前であり、空でない。重ならないことは物語帳の不変条件であり、この型は保証しない。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @explain @contract 登場人物識別子とは、物語帳の中で登場人物を指す名前のことである。空でない。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 登場人物識別子 {
    文字列: String,
}

impl M不変Data for 登場人物識別子 {}
impl MValueObject for 登場人物識別子 {}
impl MEntityIdentifier for 登場人物識別子 {}

/// @explain 登場人物識別子の生成Errorとは、登場人物識別子にする文字列が空だったときの失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("登場人物の識別子が空である")]
pub struct 登場人物識別子の生成Error;

impl M不変Data for 登場人物識別子の生成Error {}
impl MValueObject for 登場人物識別子の生成Error {}

impl 登場人物識別子 {
    /// @explain @contract 文字列から登場人物識別子を作る。空の文字列は断る。
    pub fn try_new(文字列: String) -> Result<Self, 登場人物識別子の生成Error> {
        if 文字列.is_empty() {
            return Err(登場人物識別子の生成Error);
        }
        Ok(Self { 文字列 })
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
