//! 論理画素: 開発用の起動が新しいウインドウの位置と大きさを渡すときの、論理画素で測った長さか座標の値。
//! 物理画素の値(`物理画素の実数`・`提示画像の中の物理画素の位置`)と取り違えないよう、素の `f32` を包む。開発用の実行ファイルが SengenEgui に依存せずに済むよう、SengenEgui の論理画素の型を使わず、本体が写す。

use blitz_design::{MValueObject, M不変Data};

/// 論理画素とは、表示倍率を掛ける前の画素で測った長さか座標の値のことである。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct 論理画素 {
    値: f32,
}

impl M不変Data for 論理画素 {}
impl MValueObject for 論理画素 {}

impl 論理画素 {
    /// 論理画素で測った実数から作る。定数の定義でも使えるよう const である。
    pub const fn from実数(値: f32) -> Self {
        Self { 値 }
    }

    /// 論理画素で測った実数。
    pub fn 実数(self) -> f32 {
        self.値
    }
}
