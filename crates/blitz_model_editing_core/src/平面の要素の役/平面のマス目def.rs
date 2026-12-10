//! 平面のマス目: 平面を分割した1つのマス目。x の区間と z の区間で決まる。

use blitz_design::{MValueObject, M不変Data};

use crate::{平面の頂点の位置, 既約分数の区間};

/// 平面のマス目とは、平面の、x(幅の向き)の上の既約分数の区間と z(奥行きの向き)の上の既約分数の区間の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 平面のマス目 {
    xの区間: 既約分数の区間,
    zの区間: 既約分数の区間,
}

impl M不変Data for 平面のマス目 {}
impl MValueObject for 平面のマス目 {}

impl 平面のマス目 {
    /// x の区間と z の区間から作る。
    pub fn from2軸の区間(xの区間: 既約分数の区間, zの区間: 既約分数の区間) -> Self {
        Self { xの区間, zの区間 }
    }

    /// x の上で占める区間。
    pub fn xの区間(&self) -> 既約分数の区間 {
        self.xの区間
    }

    /// z の上で占める区間。
    pub fn zの区間(&self) -> 既約分数の区間 {
        self.zの区間
    }

    // 他のマス目の2つの区間が、どちらも自分の区間の中(端を含む)にあるか。自分と等しいマス目も含む。
    pub(crate) fn 含むか(&self, 他: &Self) -> bool {
        self.xの区間.含むか(他.xの区間) && self.zの区間.含むか(他.zの区間)
    }

    // マス目の4つの角の位置。y の正の側(表)から見て反時計回り(+X から −Z へ回る向き)に並べる。
    pub(crate) fn 角の位置list(&self) -> [平面の頂点の位置; 4] {
        let (xの始まり, xの終わり) = (self.xの区間.始まり(), self.xの区間.終わり());
        let (zの始まり, zの終わり) = (self.zの区間.始まり(), self.zの区間.終わり());
        let 位置 = 平面の頂点の位置::from2軸の比;
        [位置(xの始まり, zの始まり), 位置(xの始まり, zの終わり), 位置(xの終わり, zの終わり), 位置(xの終わり, zの始まり)]
    }
}
