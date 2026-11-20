//! 属性の値の列: 領域の要素の並びと同じ長さの、値の列。

use blitz_design::{MValueObject, M不変Data};

use crate::頂点のスキンウェイト;

/// 属性の値の列とは、ある領域の要素の列と同じ長さの、要素ごとの値の列のことである。長さがその領域の要素の数に等しいことは、メッシュの不変条件である。
/// 値の種類は、真偽とスキンウェイトである。スキンウェイトは実数を含むので、この型は `Eq` を持たない。
#[derive(Debug, Clone, PartialEq)]
pub enum 属性の値の列 {
    /// 要素ごとの真偽。選択とグループが使う。
    真偽(Vec<bool>),
    /// 頂点ごとのスキンウェイト。名前がスキンウェイトの、頂点の領域の属性が使う。
    スキンウェイト(Vec<頂点のスキンウェイト>),
}

impl M不変Data for 属性の値の列 {}
impl MValueObject for 属性の値の列 {}

impl 属性の値の列 {
    /// 値の列の長さ。
    pub fn 長さ(&self) -> usize {
        match self {
            Self::真偽(列) => 列.len(),
            Self::スキンウェイト(列) => 列.len(),
        }
    }

    /// 真偽の列を、要素の並び順で参照する。値の種類が真偽でなければ `None` を返す。
    pub fn 真偽list(&self) -> Option<&[bool]> {
        match self {
            Self::真偽(列) => Some(列),
            Self::スキンウェイト(_) => None,
        }
    }

    /// スキンウェイトの列を、頂点の並び順で参照する。値の種類がスキンウェイトでなければ `None` を返す。
    pub fn スキンウェイトlist(&self) -> Option<&[頂点のスキンウェイト]> {
        match self {
            Self::真偽(_) => None,
            Self::スキンウェイト(列) => Some(列),
        }
    }
}
