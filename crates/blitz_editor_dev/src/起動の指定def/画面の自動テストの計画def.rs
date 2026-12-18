//! @explain @see 画面の自動テストの計画: 画面の自動テストが描く回数と、そこから決まるカメラを倒す描画と読み戻す描画を答える値。
//! 参照: `起動の指定def.rs`

use blitz_design::{MValueObject, M不変Data};

use crate::描く回数def::描く回数;
use crate::描画の番号def::描画の番号;
use crate::画面の自動テストdef::シーンビュー4つの自動テストに要る描画の数;

/// @explain 画面の自動テストの計画とは、画面の自動テストが描く回数と、そこから決まるカメラを倒す描画と読み戻す描画のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 画面の自動テストの計画 {
    描く回数: 描く回数,
}

impl M不変Data for 画面の自動テストの計画 {}
impl MValueObject for 画面の自動テストの計画 {}

impl 画面の自動テストの計画 {
    pub(super) fn from描く回数(描く回数: 描く回数) -> Self {
        Self { 描く回数 }
    }

    /// @explain @contract 描く回数。最後の描画が提示画像を読み戻す。
    pub(crate) fn 描く回数(&self) -> 描く回数 {
        self.描く回数
    }

    /// @explain @contract カメラを真下へ倒して絵を変える描画の番号。描く回数からシーンビュー4つの自動テストの描画を除いた前の部分の3分の1を描いた後であり、後ろの描画を足してもこの番号は変わらない。
    pub(crate) fn カメラを倒す描画の番号(&self) -> 描画の番号 {
        self.描く回数.後ろの描画を除いた三分の一の描画の番号(シーンビュー4つの自動テストに要る描画の数)
    }
}
