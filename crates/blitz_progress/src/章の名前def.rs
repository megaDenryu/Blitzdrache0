//! @proof 章の名前: 進行の定義の章の一覧に並ぶ名前。

use blitz_design::{MValueObject, M不変Data};

use crate::{空でない文字列, 進行の名前の生成Error};

/// @proof @contract 章の名前とは、進行の定義が章1つを指すために持つ、空でも空白(全角を含む Unicode の空白)だけでもない文字列のことである。改行を含んでよい。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 章の名前 {
    本体: 空でない文字列,
}

impl M不変Data for 章の名前 {}
impl MValueObject for 章の名前 {}

impl 章の名前 {
    /// @contract 文字列から作る。空か空白だけなら断る。
    pub fn try_new(文字列: String) -> Result<Self, 進行の名前の生成Error> {
        Ok(Self {
            本体: 空でない文字列::try_new(文字列)?
        })
    }

    pub fn 文字列(&self) -> &str {
        self.本体.文字列()
    }
}
