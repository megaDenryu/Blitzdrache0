//! 操作の層: 層の識別子と、操作の層の中身の組。

use blitz_design::{MEntity, M不変Data, M不変Entity};

use crate::{層の識別子, 操作の層の中身};

/// 操作の層とは、層の識別子と、下の層の結果へ当てる操作の層の中身の組のことである。同一性は層の識別子で決まる。識別子が積み重ねの中で重ならないことは、積み重ねが守る。
#[derive(Debug, Clone, PartialEq)]
pub struct 操作の層 {
    識別子: 層の識別子,
    中身: 操作の層の中身,
}

impl M不変Data for 操作の層 {}
impl M不変Entity for 操作の層 {}

impl MEntity for 操作の層 {
    type 識別子 = 層の識別子;

    fn 識別子(&self) -> &層の識別子 {
        &self.識別子
    }
}

impl 操作の層 {
    /// 識別子と中身から操作の層を作る。
    pub fn from識別子と中身(識別子: 層の識別子, 中身: 操作の層の中身) -> Self {
        Self { 識別子, 中身 }
    }

    /// 操作の層の中身。
    pub fn 中身(&self) -> &操作の層の中身 {
        &self.中身
    }
}
