//! 群の項目。

use blitz_design::{MValueObject, M不変Data};

use super::部品の状態;
use crate::幾何::矩形;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 群の項目 {
    矩形: 矩形,
    状態: 部品の状態,
}

impl M不変Data for 群の項目 {}
impl MValueObject for 群の項目 {}

impl 群の項目 {
    pub const fn from矩形と状態(矩形: 矩形, 状態: 部品の状態) -> Self {
        Self { 矩形, 状態 }
    }

    pub const fn 矩形(&self) -> 矩形 {
        self.矩形
    }

    pub const fn 状態(&self) -> 部品の状態 {
        self.状態
    }
}
