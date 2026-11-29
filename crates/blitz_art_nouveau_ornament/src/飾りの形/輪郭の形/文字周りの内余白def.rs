//! 文字周りの内余白。

use blitz_design::{MValueObject, M不変Data};

/// 文字周りの内余白とは、部品の矩形と、その中へ置く文字の矩形の間の、横と縦の余白(論理画素)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct 文字周りの内余白 {
    横: f64,
    縦: f64,
}

impl M不変Data for 文字周りの内余白 {}
impl MValueObject for 文字周りの内余白 {}

impl 文字周りの内余白 {
    /// 横の余白を替えた内余白。
    #[must_use]
    pub const fn with横(self, 横: f64) -> Self {
        Self { 横, ..self }
    }

    /// 縦の余白を替えた内余白。
    #[must_use]
    pub const fn with縦(self, 縦: f64) -> Self {
        Self { 縦, ..self }
    }

    /// 部品の左右の縁と文字の矩形の間の余白。
    pub const fn 横(&self) -> f64 {
        self.横
    }

    /// 部品の上下の縁と文字の矩形の間の余白。
    pub const fn 縦(&self) -> f64 {
        self.縦
    }
}
