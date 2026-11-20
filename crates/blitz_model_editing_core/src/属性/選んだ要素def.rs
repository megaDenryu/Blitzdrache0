//! 選んだ要素: 選択として覚える、頂点か辺か面の識別子の集まり。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{要素の領域, 辺の両端, 面の識別子, 頂点の識別子};

/// 選んだ要素とは、頂点・辺・面のうち1つの領域の要素を、識別子で指した集まりのことである。選ぶ操作が選択内容を覚え、上の層へ選択の属性として渡る。
/// 要素の番号でなく識別子で持つので、下の層で要素の数が変わっても、当て直しで今のメッシュの要素へ戻せる。空の集合は、選択を外すことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 選んだ要素 {
    /// 選んだ頂点。
    頂点(BTreeSet<頂点の識別子>),
    /// 選んだ辺。両端の頂点の識別子で指す。
    辺(BTreeSet<辺の両端>),
    /// 選んだ面。
    面(BTreeSet<面の識別子>),
}

impl M不変Data for 選んだ要素 {}
impl MValueObject for 選んだ要素 {}

impl 選んだ要素 {
    /// 選んだ要素の領域。
    pub fn 領域(&self) -> 要素の領域 {
        match self {
            Self::頂点(_) => 要素の領域::頂点,
            Self::辺(_) => 要素の領域::辺,
            Self::面(_) => 要素の領域::面,
        }
    }

    /// 選んだ要素の数。
    pub fn 要素の数(&self) -> usize {
        match self {
            Self::頂点(集合) => 集合.len(),
            Self::辺(集合) => 集合.len(),
            Self::面(集合) => 集合.len(),
        }
    }

    /// 1つも選んでいないか。空の集合は、選択を外すことである。
    pub fn 空か(&self) -> bool {
        self.要素の数() == 0
    }
}
