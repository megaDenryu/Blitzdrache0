//! @explain 面の角List: メッシュの面1つの角を、角の頂点の番号で並べた列。角が4つまでの面は確保せずに持つ。

use blitz_design::{MValueObject, M不変Data};

use super::頂点の番号;
use crate::確保を抑えたlist::{溢れたList, 確保を抑えたList};

// @explain @purpose 確保せずに持つ角の数の上限。三角形と四角形の面は、メッシュの面のほとんどを占める。
const 確保せずに持つ角の数: usize = 4;

/// @explain @purpose 面の角Listとは、メッシュの面1つの角を、角の頂点の番号で、面を表から見て反時計回りに並べた列のことである。
/// 角が4つまでなら配列に持ち、5つ以上なら確保した列に持つ(`確保を抑えたList`)。メッシュを作るたびに面の数だけ確保と解放をしないためである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 面の角List(確保を抑えたList<Vec<頂点の番号>, 確保せずに持つ角の数>);

impl M不変Data for 面の角List {}
impl MValueObject for 面の角List {}

// @explain 角が5つ以上の面は、角を確保した列に持つ。
impl 溢れたList for Vec<頂点の番号> {
    type 要素 = 頂点の番号;

    fn 空きを埋める要素() -> 頂点の番号 {
        頂点の番号::from添字(0)
    }

    fn from要素list(要素list: Vec<頂点の番号>) -> Self {
        要素list
    }

    fn 要素list(&self) -> &[頂点の番号] {
        self
    }
}

impl FromIterator<頂点の番号> for 面の角List {
    // @explain 角を順に受け取る。
    fn from_iter<I: IntoIterator<Item = 頂点の番号>>(角iter: I) -> Self {
        Self(角iter.into_iter().collect())
    }
}

impl 面の角List {
    /// @explain @contract 角の頂点の番号の列。面を表から見て反時計回りである。
    pub(super) fn 角list(&self) -> &[頂点の番号] {
        self.0.要素list()
    }
}
