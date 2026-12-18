//! @proof 空でない文字列: 章の名前と時間帯の名前が共通で持つ、空でも空白だけでもない文字列。

use blitz_design::{MValueObject, M不変Data};

use crate::進行の名前の生成Error;

/// @proof @contract 空でない文字列とは、空でも空白(全角を含む Unicode の空白)だけでもない文字列のことである。前後の空白・全角と半角・Unicode の正規化を揃えず、文字どおりに持つ。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct 空でない文字列 {
    文字列: String,
}

impl M不変Data for 空でない文字列 {}
impl MValueObject for 空でない文字列 {}

impl 空でない文字列 {
    pub(crate) fn try_new(文字列: String) -> Result<Self, 進行の名前の生成Error> {
        if 文字列.trim().is_empty() {
            return Err(進行の名前の生成Error::空か空白だけである);
        }
        Ok(Self { 文字列 })
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.文字列
    }
}
