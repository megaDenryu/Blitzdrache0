//! 改行を含まない文字列: 劇薬の種のように、1行で書く人物定義の文章。

use blitz_design::{MValueObject, M不変Data};

use crate::{文字列の生成Error, 空でない文字列};

/// 改行を含まない文字列とは、空でも空白だけでもなく、改行を含まない文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 改行を含まない文字列 {
    本体: 空でない文字列,
}

impl M不変Data for 改行を含まない文字列 {}
impl MValueObject for 改行を含まない文字列 {}

impl 改行を含まない文字列 {
    /// 文字列から作る。空か空白だけか改行を含むなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 文字列の生成Error> {
        if 文字列.contains(['\n', '\r']) {
            return Err(文字列の生成Error::改行を含む);
        }
        Ok(Self {
            本体: 空でない文字列::try_new(文字列)?
        })
    }

    /// 文字列。
    pub fn 文字列(&self) -> &str {
        self.本体.文字列()
    }
}
