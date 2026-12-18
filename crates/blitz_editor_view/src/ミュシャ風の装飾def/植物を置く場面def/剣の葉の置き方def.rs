//! @explain 百合の剣の葉1枚の置き方。

use blitz_art_nouveau_ornament::器官の絵::百合の葉と蕾::{百合の葉, 茎に付く百合の剣の葉};
use blitz_art_nouveau_ornament::植物::付くもの;
use blitz_art_nouveau_ornament::色::リトグラフの色;

use super::場面の書き方::{ラジアン, 長さと幅の寸法};

/// @explain @external 剣の葉の置き方とは、茎の上の付け根・茎の接線からの向き・長さと幅・反り・葉の色を決めた、百合の剣の葉1枚の置き方のことである。モックの `百合の剣の葉(付け根, 向き, 長さ, 幅, 反り, 色)` に当たる。
#[derive(Debug, Clone, Copy)]
pub(super) struct 剣の葉の置き方 {
    付け根: f64,
    向き: f64,
    長さ: f64,
    幅: f64,
    反り: f64,
    淡い色か: bool,
}

impl 剣の葉の置き方 {
    /// @explain 付け根・向き・長さ・幅・反りから、既定の葉の色の置き方を作る。
    pub(super) const fn from位置と寸法と反り(付け根: f64, 向き: f64, 長さ: f64, 幅: f64, 反り: f64) -> Self {
        Self {
            付け根, 向き, 長さ, 幅, 反り, 淡い色か: false
        }
    }

    /// @explain 葉の色を淡いセージにした置き方。
    #[must_use]
    pub(super) const fn with淡い葉の色(self) -> Self {
        Self { 淡い色か: true, ..self }
    }

    pub(super) fn to付くもの(&self) -> 付くもの {
        let 葉 = 百合の葉::from寸法と反り(長さと幅の寸法(self.長さ, self.幅), self.反り);
        let 色付きの葉 = if self.淡い色か { 葉.with葉の色(リトグラフの色::淡いセージ) } else { 葉 };
        付くもの::器官(茎に付く百合の剣の葉(self.付け根, ラジアン(self.向き), 色付きの葉))
    }
}
