//! @explain @contract 人物の名前: ゲームで見せる文字列。人物どうしで重なってよい。

use blitz_design::{MValueObject, M不変Data};

use crate::人物の名前の生成Error;

/// @explain 人物の名前とは、ゲームで見せる空でない文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 人物の名前 {
    文字列: String,
}

impl M不変Data for 人物の名前 {}
impl MValueObject for 人物の名前 {}

impl 人物の名前 {
    /// @explain @contract 空でない文字列から作る。空なら断る。
    pub fn try_new(文字列: String) -> Result<Self, 人物の名前の生成Error> {
        if 文字列.is_empty() {
            return Err(人物の名前の生成Error);
        }
        Ok(Self { 文字列 })
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
