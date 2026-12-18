//! @explain 選んだ要素の番号: 選択を、そのメッシュの要素の番号の集合で表す値。選択は1つの領域だけを持つため、領域ごとの選択肢の1つで表す。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use super::{辺の番号, 面の番号, 頂点の番号};

/// @explain @contract 選んだ要素の番号とは、選択を、そのメッシュの要素の番号の集合で表したもののことである。選択は1つの領域だけを持つため、領域ごとの選択肢の1つで表す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 選んだ要素の番号 {
    頂点(BTreeSet<頂点の番号>),
    辺(BTreeSet<辺の番号>),
    面(BTreeSet<面の番号>),
}

impl M不変Data for 選んだ要素の番号 {}
impl MValueObject for 選んだ要素の番号 {}

impl 選んだ要素の番号 {
    pub fn 空か(&self) -> bool {
        match self {
            Self::頂点(番号set) => 番号set.is_empty(),
            Self::辺(番号set) => 番号set.is_empty(),
            Self::面(番号set) => 番号set.is_empty(),
        }
    }
}
