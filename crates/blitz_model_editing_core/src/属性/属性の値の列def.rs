//! 属性の値の列: 領域の要素の並びと同じ長さの、値の列。

use blitz_design::{MValueObject, M不変Data};

/// 属性の値の列とは、ある領域の要素の並びと同じ長さの、要素ごとの値の列のことである。長さがその領域の要素の数に等しいことは、メッシュの不変条件である。
/// 値の種類は今は真偽だけである。ウェイトのような連続値は、使う道具が現れるときに選択肢へ足す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 属性の値の列 {
    /// 要素ごとの真偽。選択とグループが使う。
    真偽(Vec<bool>),
}

impl M不変Data for 属性の値の列 {}
impl MValueObject for 属性の値の列 {}

impl 属性の値の列 {
    /// 値の列の長さ。
    pub fn 長さ(&self) -> usize {
        match self {
            Self::真偽(列) => 列.len(),
        }
    }

    /// 真偽の列を、要素の並びの順に並べて読む。
    pub fn 真偽list(&self) -> &[bool] {
        match self {
            Self::真偽(列) => 列,
        }
    }
}
