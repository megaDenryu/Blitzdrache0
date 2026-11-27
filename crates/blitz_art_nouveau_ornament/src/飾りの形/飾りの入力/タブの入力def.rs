//! タブの入力。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::矩形;

/// タブの入力とは、枠の上に並ぶ1つのタブの矩形と、ポインタが乗っているかのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct タブの入力 {
    矩形: 矩形,
    ポインタが乗っているか: bool,
}

impl M不変Data for タブの入力 {}
impl MValueObject for タブの入力 {}

impl タブの入力 {
    /// タブの矩形と、ポインタが乗っているかから作る。矩形の下の辺が枠の上辺に当たる。
    pub const fn from矩形(矩形: 矩形, ポインタが乗っているか: bool) -> Self {
        Self { 矩形, ポインタが乗っているか }
    }

    /// タブの矩形。
    pub const fn 矩形(&self) -> 矩形 {
        self.矩形
    }

    /// ポインタが乗っているか。
    pub const fn ポインタが乗っているか(&self) -> bool {
        self.ポインタが乗っているか
    }
}
