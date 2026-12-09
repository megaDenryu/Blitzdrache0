//! 時間帯の名前: 場面の条件が指す、進行の定義の時間帯の名前。

use blitz_design::{MValueObject, M不変Data};

use crate::{文字列の生成Error, 空でない文字列};

/// 時間帯の名前とは、人物の会話の場面の条件が指す時間帯の名前のことである。進行の定義にある名前を指し、空でも空白だけでもない文字列である。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 時間帯の名前 {
    本体: 空でない文字列,
}

impl M不変Data for 時間帯の名前 {}
impl MValueObject for 時間帯の名前 {}

impl 時間帯の名前 {
    /// 文字列から作る。空か空白だけなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 文字列の生成Error> {
        Ok(Self {
            本体: 空でない文字列::try_new(文字列)?
        })
    }

    /// 文字列。
    pub fn 文字列(&self) -> &str {
        self.本体.文字列()
    }
}
