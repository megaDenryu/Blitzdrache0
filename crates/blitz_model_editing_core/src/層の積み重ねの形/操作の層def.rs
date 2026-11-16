//! 操作の層: 層の識別子と、操作の層の中身の組。

use blitz_design::{MValueObject, M不変Data};

use crate::{層の識別子, 操作の層の中身};

/// 操作の層とは、層の識別子と、下の層の結果へ当てる操作の層の中身の組のことである。識別子が積み重ねの中で重ならないことは、積み重ねが守る。
#[derive(Debug, Clone, PartialEq)]
pub struct 操作の層 {
    識別子: 層の識別子,
    中身: 操作の層の中身,
}

impl M不変Data for 操作の層 {}
impl MValueObject for 操作の層 {}

impl 操作の層 {
    /// 識別子と中身から操作の層を作る。
    pub fn new(識別子: 層の識別子, 中身: 操作の層の中身) -> Self {
        Self { 識別子, 中身 }
    }

    /// 層の識別子。
    pub fn 識別子(&self) -> 層の識別子 {
        self.識別子
    }

    /// 操作の層の中身。
    pub fn 中身(&self) -> &操作の層の中身 {
        &self.中身
    }
}
