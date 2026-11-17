//! 頂点の識別子: 頂点を、由来から決まる値で指す。

use std::sync::Arc;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::{元の要素, 箱の頂点の位置, 要素の生成操作, 頂点の役, 頂点の由来};

/// 頂点の識別子とは、頂点を、生成操作・元の要素の並び・役の組(由来)で指す値のことである。面の識別子とは別の型であり、取り違えを型が止める。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 頂点の識別子 {
    由来: Arc<頂点の由来>,
}

impl M不変Data for 頂点の識別子 {}
impl MValueObject for 頂点の識別子 {}
impl MEntityIdentifier for 頂点の識別子 {}

impl 頂点の識別子 {
    /// 由来から、頂点の識別子を作る。
    pub fn from由来(由来: 頂点の由来) -> Self {
        Self { 由来: Arc::new(由来) }
    }

    /// 元の形の層の箱が作る頂点の識別子。元の要素は無い。
    pub fn from箱の頂点(生成操作: 要素の生成操作, 位置: 箱の頂点の位置) -> Self {
        Self::from由来(頂点の由来::from生成操作と元の要素と役(生成操作, Vec::new(), 頂点の役::箱の頂点(位置)))
    }

    /// 鏡に写す層が、元の頂点を写して作る頂点の識別子。元の要素は写した元の頂点1つである。
    pub fn from鏡の像(生成操作: 要素の生成操作, 元の頂点: 頂点の識別子) -> Self {
        Self::from由来(頂点の由来::from生成操作と元の要素と役(生成操作, vec![元の要素::頂点(元の頂点)], 頂点の役::鏡の像))
    }

    /// 識別子の中身である由来。
    pub fn 由来(&self) -> &頂点の由来 {
        &self.由来
    }
}
