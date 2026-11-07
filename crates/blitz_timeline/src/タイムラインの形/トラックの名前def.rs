//! トラックを見分けて人へ見せる名前。空の名前も許す(名前を付けていないトラック)。

use blitz_design::{MValueObject, M不変Data};

/// トラックの名前とは、トラックを人へ見せる文字列のことである。種類の名前と違い、トラックを動かす種類を名指さない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct トラックの名前(String);

impl M不変Data for トラックの名前 {}
impl MValueObject for トラックの名前 {}

impl トラックの名前 {
    /// 文字列をトラックの名前として包む。
    pub fn from文字列(文字列: String) -> Self {
        Self(文字列)
    }

    /// トラックの名前を文字列で読む。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}
