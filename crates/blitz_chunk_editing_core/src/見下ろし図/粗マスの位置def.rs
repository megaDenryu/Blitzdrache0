//! @explain 粗マスの格子の中の1つの粗マスを、北西の角から東へ数えた列と南へ数えた行で指す位置。

use blitz_design::{MValueObject, M不変Data};

/// @explain 粗マスの位置とは、1つの粗マスを、北西の角の粗マスから東へ数えた列と南へ数えた行の組で指す値のことである。列と行は、名前の付いた置き換えのメソッドで1つずつ置き換える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 粗マスの位置 {
    列: u16,
    行: u16,
}

impl M不変Data for 粗マスの位置 {}
impl MValueObject for 粗マスの位置 {}

impl 粗マスの位置 {
    /// @explain 北西の角の粗マス(列0・行0)。
    pub const fn 北西の角の粗マス() -> Self {
        Self { 列: 0, 行: 0 }
    }

    #[must_use]
    pub const fn with列(self, 列: u16) -> Self {
        Self { 列, ..self }
    }

    #[must_use]
    pub const fn with行(self, 行: u16) -> Self {
        Self { 行, ..self }
    }

    /// @explain 北西の角から東へ数えた列。
    pub fn 列(&self) -> u16 {
        self.列
    }

    /// @explain 北西の角から南へ数えた行。
    pub fn 行(&self) -> u16 {
        self.行
    }
}
