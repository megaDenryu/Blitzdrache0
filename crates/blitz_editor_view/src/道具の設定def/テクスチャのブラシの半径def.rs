//! @purpose @see テクスチャのブラシの半径: テクスチャを塗るブラシの半径を、画像の画素で数えた値。
//! 工程の外: 道具の設定。利用者が変えて道具の働きを決める値である。
//! 層4はコアの `画素で数えた半径` を知らないため、道具の設定が持つこの型を別に置き、層6がストロークを始めるときにコアの型へ写す。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断9と、節「U9-0」。

use std::ops::RangeInclusive;

use blitz_design::{MValueObject, M不変Data};

/// @explain テクスチャのブラシの半径とは、テクスチャを塗るブラシが届く、ブラシの軌跡からの距離の上限を、画像の画素で数えた正の有限値のことである。UV の図の拡大率に依らない。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct テクスチャのブラシの半径(f32);

impl M不変Data for テクスチャのブラシの半径 {}
impl MValueObject for テクスチャのブラシの半径 {}

impl テクスチャのブラシの半径 {
    /// @contract 半径のつまみで選べる、画像の画素で数えた半径の範囲。範囲の端の値は、どちらも `テクスチャのブラシの半径::from画素の数` の検査を通る。
    pub const スライダーの範囲: RangeInclusive<f32> = 1.0..=256.0;

    /// @purpose @contract 初めの半径。4096 四方までの画像を UV のパネルで塗り始めるときに、ストロークが見える太さとして決めた 16 画素である。`スライダーの範囲` の中にあり、検査を通る。
    pub const 初めの値: Self = Self(16.0);

    /// @explain 画素の数から作る。正の有限値でなければ(非数を含む) None を返す。
    pub fn from画素の数(画素の数: f32) -> Option<Self> {
        (画素の数.is_finite() && 画素の数 > 0.0).then_some(Self(画素の数))
    }

    pub fn 画素の数(&self) -> f32 {
        self.0
    }
}
