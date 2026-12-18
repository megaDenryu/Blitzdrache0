//! @explain 属性の領域: 属性の値を要素ごとに持つ単位。要素(頂点・辺・面)か、面の角である。

use blitz_design::{MValueObject, M不変Data};

use crate::要素の領域;

/// @explain @contract 属性の領域とは、属性の値を要素ごとに持つ単位のことであり、要素(頂点・辺・面)か、面の角である。
/// シーンビューで選ぶ要素の種類(`要素の領域`)とは別の型であり、選ぶ領域に面の角が無いことを型で示す。選択とグループは要素の領域にだけ置き、UV は面の角の領域にだけ置く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 属性の領域 {
    要素(要素の領域),
    /// @explain 面の角。面と、その角の頂点の組ごとに値を持つ。
    面の角,
}

impl M不変Data for 属性の領域 {}
impl MValueObject for 属性の領域 {}

impl From<要素の領域> for 属性の領域 {
    fn from(領域: 要素の領域) -> Self {
        Self::要素(領域)
    }
}

impl 属性の領域 {
    /// @explain 要素の領域なら、その要素の領域を返す。面の角なら `None` を返す。
    pub fn 要素の領域(&self) -> Option<要素の領域> {
        match self {
            Self::要素(領域) => Some(*領域),
            Self::面の角 => None,
        }
    }
}
