//! 当て直した要素: 当て直しが見つけた、今のメッシュの要素の番号の集まり。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::属性::選択の属性;
use crate::{位相つきのメッシュ, 属性の値List, 要素の領域, 辺の番号, 面の番号, 頂点の番号};

/// 当て直した要素とは、「選ぶ」で覚えた要素を当て直して見つけた、今のメッシュの頂点か辺か面の番号の集まりのことである。番号は今のメッシュの中だけの値であり、保存しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 当て直した要素 {
    /// 当て直した頂点。
    頂点(BTreeSet<頂点の番号>),
    /// 当て直した辺。
    辺(BTreeSet<辺の番号>),
    /// 当て直した面。
    面(BTreeSet<面の番号>),
}

impl M不変Data for 当て直した要素 {}
impl MValueObject for 当て直した要素 {}

impl 当て直した要素 {
    // 当て直して見つかった番号の要素だけが真で、同じ領域のほかの要素が偽になる選択の属性。値の列の長さは今のメッシュのその領域の要素数に等しい。
    pub(crate) fn to選択の属性(&self, 今のメッシュ: &位相つきのメッシュ) -> 選択の属性 {
        match self {
            Self::頂点(番号set) => 選択の属性::from領域と値list(要素の領域::頂点, 属性の値List::真偽(今のメッシュ.頂点list().iter頂点の番号と頂点().map(|(番号, _)| 番号set.contains(&番号)).collect())),
            Self::辺(番号set) => 選択の属性::from領域と値list(要素の領域::辺, 属性の値List::真偽(今のメッシュ.辺list().iter辺の番号と辺().map(|(番号, _)| 番号set.contains(&番号)).collect())),
            Self::面(番号set) => 選択の属性::from領域と値list(要素の領域::面, 属性の値List::真偽(今のメッシュ.面list().iter面の番号と面().map(|(番号, _)| 番号set.contains(&番号)).collect())),
        }
    }
}
