//! @explain @coupled 人物の識別子: 人物定義の識別子と同じ文字列で、実行時の名簿で人物を区別する唯一の鍵。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::人物の識別子の生成Error;

/// @explain @coupled 人物の識別子とは、人物を指す空でない文字列のことである。人物定義の識別子と同じ文字列である。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 人物の識別子 {
    文字列: String,
}

impl M不変Data for 人物の識別子 {}
impl MValueObject for 人物の識別子 {}
impl MEntityIdentifier for 人物の識別子 {}

impl 人物の識別子 {
    /// @explain @contract 空でない文字列から作る。空なら断る。
    pub fn try_new(文字列: String) -> Result<Self, 人物の識別子の生成Error> {
        if 文字列.is_empty() {
            return Err(人物の識別子の生成Error);
        }
        Ok(Self { 文字列 })
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
