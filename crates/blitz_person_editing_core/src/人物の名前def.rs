//! 人物の名前: ゲームで見せる人物の名前。

use blitz_design::{MValueObject, M不変Data};

use crate::{改行を含まない文字列, 文字列の生成Error};

/// 人物の名前とは、ゲームで見せる、空でも空白だけでもなく改行を含まない文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 人物の名前 {
    本体: 改行を含まない文字列,
}

impl M不変Data for 人物の名前 {}
impl MValueObject for 人物の名前 {}

impl 人物の名前 {
    /// 文字列から作る。空か空白だけか改行を含むなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 文字列の生成Error> {
        Ok(Self {
            本体: 改行を含まない文字列::try_new(文字列)?
        })
    }

    /// 文字列。
    pub fn 文字列(&self) -> &str {
        self.本体.文字列()
    }
}
