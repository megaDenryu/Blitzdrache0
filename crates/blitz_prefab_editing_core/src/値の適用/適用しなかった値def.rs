//! 適用しなかった値: プレハブに適用しなかった公開パラメータの値1つの、識別子と理由の組。識別子は、値を入れた先のプレハブが発行した番号である。

use blitz_design::{MValueObject, M不変Data};

use super::値を適用しなかった理由;
use crate::公開パラメータの識別子;

/// 適用しなかった値とは、プレハブに適用しなかった公開パラメータの値1つの、公開パラメータの識別子と、適用しなかった理由の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 適用しなかった値 {
    識別子: 公開パラメータの識別子,
    理由: 値を適用しなかった理由,
}

impl M不変Data for 適用しなかった値 {}
impl MValueObject for 適用しなかった値 {}

impl 適用しなかった値 {
    pub(crate) fn from識別子と理由(識別子: 公開パラメータの識別子, 理由: 値を適用しなかった理由) -> Self {
        Self { 識別子, 理由 }
    }

    /// 適用しなかった値の、公開パラメータの識別子。
    pub fn 識別子(&self) -> 公開パラメータの識別子 {
        self.識別子
    }

    /// 適用しなかった理由。
    pub fn 理由(&self) -> 値を適用しなかった理由 {
        self.理由
    }
}
