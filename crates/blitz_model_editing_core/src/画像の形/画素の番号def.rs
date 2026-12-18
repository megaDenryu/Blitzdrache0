//! @explain 画素の番号: 画像の画素1つの列と行。ブラシが画素ごとに軌跡までの距離を測るときに使う。

use blitz_design::{MValueObject, M不変Data};

use super::{区画の位置, 画像の区画};

// @proof @explain 画素の番号とは、画像の画素1つの、左から数えた列と上から数えた行の組のことである。画素の中心は (列 + 0.5, 行 + 0.5) である。
// 列と行は同じ種類の数なので、既定の値(列0・行0)から `with列`・`with行` で1つずつ置き換えて作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct 画素の番号 {
    列: u16,
    行: u16,
}

impl M不変Data for 画素の番号 {}
impl MValueObject for 画素の番号 {}

impl 画素の番号 {
    #[must_use]
    pub(super) fn with列(self, 列: u16) -> Self {
        Self { 列, ..self }
    }

    #[must_use]
    pub(super) fn with行(self, 行: u16) -> Self {
        Self { 行, ..self }
    }

    pub(super) fn 列(&self) -> u16 {
        self.列
    }

    pub(super) fn 行(&self) -> u16 {
        self.行
    }

    // @explain @contract この画素が、区画の画素配列の中で何番目の要素かを計算する。前提: この画素は引数 `区画` が指す区画の内部にあり、`区画の幅` はその区画の幅である。
    pub(super) fn calc区画の中の添字(&self, 区画: 区画の位置, 区画の幅: u16) -> usize {
        let 一辺 = 画像の区画::一辺の画素の数;
        usize::from(self.行 - 区画.行() * 一辺) * usize::from(区画の幅) + usize::from(self.列 - 区画.列() * 一辺)
    }
}
