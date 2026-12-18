//! @explain メッシュの頂点: 識別子と位置の組。

use blitz_design::{MEntity, M不変Data, M不変Entity};
use blitz_math::{ローカル, 位置};

use crate::頂点の識別子;

/// @explain @contract メッシュの頂点とは、頂点の識別子と、モデルの原点を基準とする位置の組のことである。同一性は頂点の識別子で決まる。
#[derive(Debug, Clone, PartialEq)]
pub struct メッシュの頂点 {
    識別子: 頂点の識別子,
    位置: 位置<ローカル>,
}

impl M不変Data for メッシュの頂点 {}
impl M不変Entity for メッシュの頂点 {}

impl MEntity for メッシュの頂点 {
    type 識別子 = 頂点の識別子;

    fn 識別子(&self) -> &頂点の識別子 {
        &self.識別子
    }
}

impl メッシュの頂点 {
    /// @explain 識別子と位置から頂点を作る。メッシュの組み立て器と、スキンウェイトの控えの形が使う。
    pub(crate) fn from識別子と位置(識別子: 頂点の識別子, 位置: 位置<ローカル>) -> Self {
        Self { 識別子, 位置 }
    }

    /// @explain 頂点の位置。モデルの原点を基準とする。
    pub fn 位置(&self) -> 位置<ローカル> {
        self.位置
    }
}
