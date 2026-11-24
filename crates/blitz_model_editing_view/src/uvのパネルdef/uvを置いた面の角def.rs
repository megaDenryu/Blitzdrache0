//! UVを置いた面の角: UV を置いた面の角の、面の角の番号と、角の頂点の番号と、UV の位置の組。
//! 面の角を拾う計算・選んだ面の角を取り出す計算・図形を作る計算が、同じ3つの値(面の角の番号・頂点の番号・UV の位置)を読むため、タプルではなく名前のある構造体にして、読む側が要素の並び順を取り違えないようにする。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{UVの位置, 面の角の番号, 頂点の番号};

/// UVを置いた面の角とは、UV を置いた(未設定でない)面の角の、面の角の番号と、その角の頂点の番号と、置いた UV の位置の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct UVを置いた面の角 {
    面の角: 面の角の番号,
    頂点: 頂点の番号,
    位置: UVの位置,
}

impl M不変Data for UVを置いた面の角 {}
impl MValueObject for UVを置いた面の角 {}

impl UVを置いた面の角 {
    /// 面の角の番号と、角の頂点の番号と、UV の位置から作る。
    pub(crate) fn new(面の角: 面の角の番号, 頂点: 頂点の番号, 位置: UVの位置) -> Self {
        Self { 面の角, 頂点, 位置 }
    }

    /// 面の角の番号。
    pub(crate) fn 面の角(&self) -> 面の角の番号 {
        self.面の角
    }

    /// 角の頂点の番号。
    pub(crate) fn 頂点(&self) -> 頂点の番号 {
        self.頂点
    }

    /// 置いた UV の位置。
    pub(crate) fn 位置(&self) -> UVの位置 {
        self.位置
    }
}
