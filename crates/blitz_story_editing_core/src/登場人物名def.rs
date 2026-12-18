//! @explain 登場人物の名前。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 登場人物名とは、登場人物の表示名のことである。参照には使わず(参照は `登場人物識別子` が担う)、自由に変えられる。空でもよい。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 登場人物名 {
    文字列: String,
}

impl M不変Data for 登場人物名 {}
impl MValueObject for 登場人物名 {}

impl 登場人物名 {
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
