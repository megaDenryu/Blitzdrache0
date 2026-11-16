//! メッシュの面: 識別子と角の並びの組。

use blitz_design::{MEntity, M不変Data, M不変Entity};

use crate::{面の識別子, 頂点の番号};

/// メッシュの面とは、面の識別子と、角の並びの組のことである。同一性は面の識別子で決まる。角は、そのメッシュの中の頂点の番号であり、面を表から見て反時計回りに並べる。角は3つ以上で、同じ頂点を2回使わず、三角形とは限らない。
#[derive(Debug, Clone, PartialEq)]
pub struct メッシュの面 {
    識別子: 面の識別子,
    角list: Vec<頂点の番号>,
}

impl M不変Data for メッシュの面 {}
impl M不変Entity for メッシュの面 {}

impl MEntity for メッシュの面 {
    type 識別子 = 面の識別子;

    fn 識別子(&self) -> &面の識別子 {
        &self.識別子
    }
}

impl メッシュの面 {
    /// 識別子と角の並びから面を作る。メッシュのビルダーだけが使い、角の検めはビルダーが済ませる。
    pub(super) fn from識別子と角(識別子: 面の識別子, 角list: Vec<頂点の番号>) -> Self {
        Self { 識別子, 角list }
    }

    /// 面の角の並び。表から見て反時計回りである。
    pub fn 角list(&self) -> &[頂点の番号] {
        &self.角list
    }
}
