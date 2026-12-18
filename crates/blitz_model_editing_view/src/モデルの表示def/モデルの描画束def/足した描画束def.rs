//! @explain @coupled 足した描画束: モデルの描画束が描画束の出どころへ足した面と材質の組。面と材質は同時に足し、同時に外すので、1つの値で持つ。
//! 描画束を足す・差し替える・頂点だけを書き換える・外す流れは `モデルの描画束` が持ち、この値は、前に足した面と材質を、次に揃える面と材質と比べる操作と、位相を使い回して頂点の列だけを替える操作を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::{メッシュデータ, メッシュ頂点属性};

use super::super::描画束の材質list::描画束の材質List;

/// @explain @contract 足した描画束とは、モデルの描画束が描画束の出どころへ足した面のデータ(メッシュデータ)と、描画束の材質Listの組のことである。構築した後に値が変わらない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 足した描画束 {
    面: メッシュデータ,
    材質: 描画束の材質List,
}

impl M不変Data for 足した描画束 {}
impl MValueObject for 足した描画束 {}

impl 足した描画束 {
    pub(super) fn from面と材質(面: メッシュデータ, 材質: 描画束の材質List) -> Self {
        Self { 面, 材質 }
    }

    pub(super) fn 面(&self) -> &メッシュデータ {
        &self.面
    }

    pub(super) fn 材質(&self) -> &描画束の材質List {
        &self.材質
    }

    /// @explain 面の三角形の添字の列とプリミティブ列と頂点の数(位相)と、材質が、足したものと同じか。真なら、頂点だけを書き換えられる。
    pub(super) fn 同じ位相と材質か(&self, 面: &メッシュデータ, 材質: &描画束の材質List) -> bool {
        self.面.インデックス一覧 == 面.インデックス一覧 && self.面.プリミティブ列 == 面.プリミティブ列 && self.面.頂点一覧.len() == 面.頂点一覧.len() && self.同じ材質か(材質)
    }

    pub(super) fn 同じ頂点か(&self, 面: &メッシュデータ) -> bool {
        self.面.頂点一覧 == 面.頂点一覧
    }

    pub(super) fn 同じ材質か(&self, 材質: &描画束の材質List) -> bool {
        self.材質 == *材質
    }

    /// @explain @contract 面の位相(三角形の添字の列とプリミティブ列)と材質はそのままに、面の頂点の列を替えた値を返す。添字の列は複製しない。頂点の数が足した面と違えば panic する(同じ位相の面の頂点の列だけを渡すという前提が破られた)。
    #[must_use]
    pub(super) fn with頂点list(self, 頂点list: Vec<メッシュ頂点属性>) -> Self {
        assert_eq!(頂点list.len(), self.面.頂点一覧.len(), "頂点だけを替える面の頂点の数が、足した面の頂点の数と違う");
        Self {
            面: メッシュデータ { 頂点一覧: 頂点list, ..self.面 },
            材質: self.材質,
        }
    }

    #[must_use]
    pub(super) fn with材質(self, 材質: 描画束の材質List) -> Self {
        Self { 面: self.面, 材質 }
    }
}
