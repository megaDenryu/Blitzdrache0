//! @proof 切り落とした面の外周のうち、入力の向きに続けてたどれる部分。
use super::切った後の頂点番号def::切った後の頂点番号;

use crate::{メッシュの面, 位相つきのメッシュ, 元の要素, 要素の生成操作, 面の役, 面の由来, 面の識別子};
use blitz_design::{MEntity, MValueObject, M不変Data};

/// @proof 入力面の角の順とは、面を構成する入力頂点を角の並び順で指す添字である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 入力面の角の順(pub(super) usize);

impl M不変Data for 入力面の角の順 {}
impl MValueObject for 入力面の角の順 {}

/// @proof 残る外周とは、切った後に1つの輪を組むための頂点の列と、そこに含まれる最初の入力角の順である。
pub(super) struct 残る外周 {
    pub(super) 最初の角: 入力面の角の順,
    pub(super) 頂点list: Vec<切った後の頂点番号>,
}

impl 残る外周 {
    pub(super) fn calc面の識別子(&self, 入力: &位相つきのメッシュ, 面: &メッシュの面, 操作: 要素の生成操作, 最初に残る角: usize) -> 面の識別子 {
        if self.最初の角.0 == 最初に残る角 {
            return 面.識別子().clone();
        }
        let 角 = 入力.頂点list().頂点(面.角list()[self.最初の角.0]).識別子();
        let 元list = vec![元の要素::面(面.識別子().clone()), 元の要素::頂点(角.clone())];
        面の識別子::from由来(面の由来::from生成操作と元の要素と役(操作, 元list, 面の役::鏡で切り分けた欠片))
    }
}
