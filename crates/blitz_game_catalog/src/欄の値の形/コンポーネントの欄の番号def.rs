//! コンポーネントの欄の番号: 欄の値のうち、0から始まる番号の値。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// コンポーネントの欄の番号とは、欄の値のうち、0から始まる番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct コンポーネントの欄の番号(u32);

impl M不変Data for コンポーネントの欄の番号 {}
impl MValueObject for コンポーネントの欄の番号 {}

impl コンポーネントの欄の番号 {
    /// 番号から作る。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    /// 番号。
    pub const fn 番号(&self) -> u32 {
        self.0
    }
}
