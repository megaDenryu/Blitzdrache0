//! @explain 当て直しの結果: 当て直した要素と、当て直せたかを表す層の状態の組。

use blitz_design::{MValueObject, M不変Data};

use super::当て直した要素;
use crate::層の状態;

/// @explain @contract 当て直しの結果とは、「選ぶ」で覚えた要素を今のメッシュへ当て直したときの、当てた要素と、当て直せたかを表す層の状態の組のことである。
/// 状態は、全部を当てた・当て先の一部を失った・当て先の全部を失ったの3つのどれかである(大きさが上限を超えた状態は、当て直しからは出ない)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 当て直しの結果 {
    当てた要素: 当て直した要素,
    状態: 層の状態,
}

impl M不変Data for 当て直しの結果 {}
impl MValueObject for 当て直しの結果 {}

impl 当て直しの結果 {
    // @explain 当てた要素と状態から作る。状態は、覚えた要素のそれぞれに当て先が1つ以上あったかで決める(覚えた要素の数と当てた要素の数は比べない)。
    pub(crate) fn from当てた要素と状態(当てた要素: 当て直した要素, 状態: 層の状態) -> Self {
        Self { 当てた要素, 状態 }
    }

    // @explain 今のメッシュの、当てた要素。
    pub(crate) fn 当てた要素(&self) -> &当て直した要素 {
        &self.当てた要素
    }

    // @explain 当て直せたかを表す状態。
    pub(crate) fn 状態(&self) -> 層の状態 {
        self.状態
    }
}
