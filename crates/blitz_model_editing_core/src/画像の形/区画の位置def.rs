//! 区画の位置: 画像を一辺64画素の格子で切ったときの、区画1つの列と行。

use blitz_design::{MValueObject, M不変Data};

/// 区画の位置とは、画像を一辺64画素の格子で切ったときの、区画1つの格子の中の列と行の組のことである。左上の区画が列0・行0である。
/// 順序(`Ord`)は行を優先し、同じ行の中では列の昇順(行優先)であり、画像が区画を並べる順と同じである。格子の中にあるかは、画像が確認する。
/// 既定の値は列0・行0である。列と行は同じ種類の数なので、取り違えないように `with列`・`with行` で1つずつ置き換えて作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct 区画の位置 {
    行: u16, // Ord の比較を行から始めるため、行を先に置く
    列: u16,
}

impl M不変Data for 区画の位置 {}
impl MValueObject for 区画の位置 {}

impl 区画の位置 {
    /// 列を置き換えた位置。
    #[must_use]
    pub fn with列(self, 列: u16) -> Self {
        Self { 列, ..self }
    }

    /// 行を置き換えた位置。
    #[must_use]
    pub fn with行(self, 行: u16) -> Self {
        Self { 行, ..self }
    }

    /// 格子の中の列。
    pub fn 列(&self) -> u16 {
        self.列
    }

    /// 格子の中の行。
    pub fn 行(&self) -> u16 {
        self.行
    }
}
