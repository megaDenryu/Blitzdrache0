//! 麦の茎に付ける葉ごとの付け根と寸法。

use blitz_design::{MValueObject, M不変Data};

use crate::器官の絵::器官の寸法;

/// 麦の葉の位置と寸法とは、麦の茎に付く葉の付け根と、基準の長さに対する葉の寸法のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 麦の葉の位置と寸法 {
    付け根: f64,
    寸法: 器官の寸法,
}

impl M不変Data for 麦の葉の位置と寸法 {}
impl MValueObject for 麦の葉の位置と寸法 {}

impl 麦の葉の位置と寸法 {
    /// 付け根と寸法から作る。
    pub const fn from付け根と寸法(付け根: f64, 寸法: 器官の寸法) -> Self {
        Self { 付け根, 寸法 }
    }

    pub(super) const fn 付け根(&self) -> f64 {
        self.付け根
    }

    pub(super) const fn 寸法(&self) -> 器官の寸法 {
        self.寸法
    }
}
