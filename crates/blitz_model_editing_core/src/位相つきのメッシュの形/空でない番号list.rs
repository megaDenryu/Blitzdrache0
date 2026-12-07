//! 空でない番号List: 要素の番号を1つ以上並べた列。引き継ぎの `混ぜる` が使い、空の列を型の上で作れないようにする。

use blitz_design::{MValueObject, M不変Data};

/// 空でない番号Listとは、要素の番号を1つ以上並べた列のことである。先頭の1つと、残りの列で持つので、空の列を作れない。
/// 混ぜる引き継ぎの材料であり、混ぜる元が無い引き継ぎを、型の上で作れないようにするために置く。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 空でない番号List<番号> {
    先頭: 番号,
    残り: Vec<番号>,
}

impl<番号: Clone> M不変Data for 空でない番号List<番号> {}
impl<番号: Clone + PartialEq> MValueObject for 空でない番号List<番号> {}

impl<番号: Copy> 空でない番号List<番号> {
    /// 先頭の1つと、残りの列から、空でない番号Listを作る。
    pub fn from先頭と残り(先頭: 番号, 残り: Vec<番号>) -> Self {
        Self { 先頭, 残り }
    }

    /// 先頭の番号。
    pub fn 先頭(&self) -> 番号 {
        self.先頭
    }

    /// 先頭を除いた、残りの番号。
    pub fn 残り(&self) -> &[番号] {
        &self.残り
    }

    /// 先頭から順に、全部の番号を取り出す。
    pub fn iter番号(&self) -> impl Iterator<Item = 番号> + Clone {
        std::iter::once(self.先頭).chain(self.残り.iter().copied())
    }
}
