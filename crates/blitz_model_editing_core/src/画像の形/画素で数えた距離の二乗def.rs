//! @explain 画素で数えた距離の二乗: 画素の中心からブラシの軌跡までの距離を、画像の画素で数えて二乗した値。ストロークが画素ごとに最も近づいた距離として持ち、ブラシが塗る割合を決める。

use blitz_design::{MValueObject, M不変Data};

// @explain @purpose 画素で数えた距離の二乗とは、画素の中心からブラシの軌跡までの距離を画像の画素で数え、二乗した0以上の値のことである。無限大(`無限に遠い`)も表す。
// 距離を比較するだけなら平方根が要らないため、二乗のまま保持して比較し、最小を取る。半径の外かどうかの判定と半径に対する比の計算は、`画素で数えた半径::find距離の比` が1か所で行う。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub(super) struct 画素で数えた距離の二乗(f32);

impl M不変Data for 画素で数えた距離の二乗 {}
impl MValueObject for 画素で数えた距離の二乗 {}

impl 画素で数えた距離の二乗 {
    // @explain 最小を取るときの単位元(どの距離と最小を取っても相手の距離になる値)。ストロークがまだ軌跡からの距離を測っていない画素の距離に使う。
    pub(super) const 無限に遠い: Self = Self(f32::INFINITY);

    // @contract 距離の二乗の値から作る。前提: 値は0以上である(差の二乗の和として計算する)。
    pub(super) fn from値(値: f32) -> Self {
        Self(値)
    }

    pub(super) fn 値(&self) -> f32 {
        self.0
    }

    // @explain 2つの距離のうち近い方を返す。
    #[must_use]
    pub(super) fn calc近い方(self, 相手: Self) -> Self {
        if 相手.0 < self.0 { 相手 } else { self }
    }
}
