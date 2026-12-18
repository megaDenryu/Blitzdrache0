//! @explain @purpose 論理画素: 開発用の起動が新しいウインドウの位置と大きさを渡すときの、論理画素で測った長さか座標の値。
//! 物理画素の値(`物理画素の実数`・`提示画像の中の物理画素の位置`)と取り違えないよう、素の `f32` を包む。開発用の実行ファイルが SengenEgui に依存せずに済むよう、SengenEgui の論理画素の型を使わず、本体が写す。

use blitz_design::{MValueObject, M不変Data};

/// @explain 論理画素とは、表示倍率を掛ける前の画素で測った長さか座標の値のことである。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 論理画素 {
    値: f32,
}

impl M不変Data for 論理画素 {}
impl MValueObject for 論理画素 {}

impl 論理画素 {
    /// @contract 論理画素で測った有限の実数から作る。NaN と無限大は受け付けない。
    pub const fn from実数(値: f32) -> Self {
        assert!(値.is_finite(), "論理画素の値は有限でなければならない");
        Self { 値 }
    }

    pub(super) const fn 実数(self) -> f32 {
        self.値
    }
}
