//! 当てなかった値: プレハブに当てなかった公開パラメータの値1つの、識別子と理由の組。識別子は、値を入れた先のプレハブが発行した番号である。

use blitz_design::{MValueObject, M不変Data};

use super::値を当てなかった理由;
use crate::公開パラメータの識別子;

/// 当てなかった値とは、プレハブに当てなかった公開パラメータの値1つの、公開パラメータの識別子と、当てなかった理由の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 当てなかった値 {
    識別子: 公開パラメータの識別子,
    理由: 値を当てなかった理由,
}

impl M不変Data for 当てなかった値 {}
impl MValueObject for 当てなかった値 {}

impl 当てなかった値 {
    pub(crate) fn from識別子と理由(識別子: 公開パラメータの識別子, 理由: 値を当てなかった理由) -> Self {
        Self { 識別子, 理由 }
    }

    /// 当てなかった値の、公開パラメータの識別子。
    pub fn 識別子(&self) -> 公開パラメータの識別子 {
        self.識別子
    }

    /// 当てなかった理由。
    pub fn 理由(&self) -> 値を当てなかった理由 {
        self.理由
    }
}
