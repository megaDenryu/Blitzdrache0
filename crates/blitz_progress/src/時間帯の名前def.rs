//! 時間帯の名前: 進行の定義の時間帯の一覧に並ぶ名前。

use blitz_design::{MValueObject, M不変Data};

use crate::{名前の本文, 進行の名前の生成Error};

/// 時間帯の名前とは、進行の定義の時間帯の一覧に並ぶ、時間帯の名前のことである。空でも空白だけでもない文字列であり、改行を含んでよい。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 時間帯の名前 {
    本体: 名前の本文,
}

impl M不変Data for 時間帯の名前 {}
impl MValueObject for 時間帯の名前 {}

impl 時間帯の名前 {
    /// 文字列から作る。空か空白だけなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 進行の名前の生成Error> {
        Ok(Self {
            本体: 名前の本文::try_new(文字列)?,
        })
    }

    /// 文字列。
    pub fn 文字列(&self) -> &str {
        self.本体.文字列()
    }
}
