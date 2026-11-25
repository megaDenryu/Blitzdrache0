//! テクスチャの筆の半径: テクスチャを塗る筆の半径を、画像の画素で数えた値。
//! 層4はコアの `画素の半径` を知らないため、道具の設定が持つこの型を別に置き、層6が一筆を始めるときにコアの型へ写す。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断9と、節「U9-0」。

use blitz_design::{MValueObject, M不変Data};

/// テクスチャの筆の半径とは、テクスチャを塗る筆が届く、筆の軌跡からの距離の上限を、画像の画素で数えた正の有限値のことである。UV の図の拡大率に依らない。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct テクスチャの筆の半径(f32);

impl M不変Data for テクスチャの筆の半径 {}
impl MValueObject for テクスチャの筆の半径 {}

impl テクスチャの筆の半径 {
    /// 画素の数から作る。正の有限値でなければ(非数を含む)無い。
    pub fn from画素の数(画素の数: f32) -> Option<Self> {
        (画素の数.is_finite() && 画素の数 > 0.0).then_some(Self(画素の数))
    }

    /// 半径の画素の数。
    pub fn 画素の数(&self) -> f32 {
        self.0
    }
}
