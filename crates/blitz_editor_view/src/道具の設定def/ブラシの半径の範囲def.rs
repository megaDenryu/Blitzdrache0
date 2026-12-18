//! @explain ブラシの半径の範囲: ブラシの設定のスライダーで選べる影響半径の最小と最大。道具が、塗る形の大きさに合わせて決めて渡す。
//! 工程の外: 道具の設定。半径のスライダーで選べる範囲であり、道具の設定の欄が使う。

use std::ops::RangeInclusive;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::影響半径;

/// @explain @contract ブラシの半径の範囲とは、ブラシの設定のスライダーで選べる影響半径の最小と最大の組のことであり、最小は最大より小さい。モデルとチャンクで形の大きさが違うため、道具が決めて渡す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ブラシの半径の範囲 {
    最小: 影響半径,
    最大: 影響半径,
}

impl M不変Data for ブラシの半径の範囲 {}
impl MValueObject for ブラシの半径の範囲 {}

impl ブラシの半径の範囲 {
    /// @contract 最小が最大より小さいことを確認して作る。満たさなければ無い。
    pub fn from最小と最大(最小: 影響半径, 最大: 影響半径) -> Option<Self> {
        (最小.長さ() < 最大.長さ()).then_some(Self { 最小, 最大 })
    }

    pub fn 最小(&self) -> 影響半径 {
        self.最小
    }

    pub fn 最大(&self) -> 影響半径 {
        self.最大
    }

    /// @explain スライダーへ渡す、メートルの範囲。
    pub fn toスライダーの範囲(&self) -> RangeInclusive<f32> {
        self.最小.長さ().値()..=self.最大.長さ().値()
    }
}
