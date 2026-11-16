//! 面の識別子: 面を、由来から決まる値で指す。

use std::sync::Arc;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::{元の要素, 箱の面のマス目, 要素を作った者, 面の役, 面の由来};

/// 面の識別子とは、面を、作った者・元の要素の並び・役の組(由来)で指す値のことである。頂点の識別子とは別の型であり、取り違えを型が止める。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 面の識別子 {
    由来: Arc<面の由来>,
}

impl M不変Data for 面の識別子 {}
impl MValueObject for 面の識別子 {}
impl MEntityIdentifier for 面の識別子 {}

impl 面の識別子 {
    /// 由来から、面の識別子を作る。
    pub fn from由来(由来: 面の由来) -> Self {
        Self { 由来: Arc::new(由来) }
    }

    /// 元の形の層の箱が作る面の識別子。元の要素は無い。
    pub fn from箱の面のマス目(作った者: 要素を作った者, マス目: 箱の面のマス目) -> Self {
        Self::from由来(面の由来::from作った者と元の要素と役(作った者, Vec::new(), 面の役::箱の面のマス目(マス目)))
    }

    /// 鏡に写す層が、元の面を写して作る面の識別子。元の要素は写した元の面1つである。
    pub fn from鏡の像(作った者: 要素を作った者, 元の面: 面の識別子) -> Self {
        Self::from由来(面の由来::from作った者と元の要素と役(作った者, vec![元の要素::面(元の面)], 面の役::鏡の像))
    }

    /// 識別子の中身である由来。
    pub fn 由来(&self) -> &面の由来 {
        &self.由来
    }
}
