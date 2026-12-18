//! @explain @coupled 識別色: 地表材質の層を見分けるための、不透明な sRGB の赤・緑・青の色。三次元の地面の層のタイルと同じ色(`識別色の地表の材質::層の識別色`)である。
//! 見下ろし図の下地は4層の識別色を重みで混ぜ、粗マスの塗りは層の識別色を半透明で塗る。色の成分を生の配列で引き回さず、混ぜるための実数の成分と、図に塗る色へ変換するメソッドをこの型が持つ。

use blitz_chunk_editing_core::地表材質::地表材質の層;
use blitz_design::{MValueObject, M不変Data};
use sengen_egui::色;

use crate::識別色の地表の材質def::層の識別色;

/// @explain 識別色とは、地表材質の層を見分けるための、不透明な sRGB の赤・緑・青の3成分の色のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 識別色 {
    赤: u8,
    緑: u8,
    青: u8,
}

impl M不変Data for 識別色 {}
impl MValueObject for 識別色 {}

impl 識別色 {
    pub fn from層(層: 地表材質の層) -> Self {
        let 番号 = match 層 {
            地表材質の層::草 => 0,
            地表材質の層::泥 => 1,
            地表材質の層::岩 => 2,
            地表材質の層::砂 => 3,
        };
        let [赤, 緑, 青, _] = 層の識別色[番号];
        Self { 赤, 緑, 青 }
    }

    /// @explain 重みで混ぜる計算のための、赤・緑・青の順の0から255の実数の成分。
    pub fn 実数の成分(&self) -> [f64; 3] {
        [self.赤, self.緑, self.青].map(f64::from)
    }

    /// @explain 不透明度(0から255)を付けて、見下ろし図の図形に塗る色にする。
    pub fn 不透明度を付けた図の色(&self, 不透明度: u8) -> 色 {
        色::from_rgba_unmultiplied(self.赤, self.緑, self.青, 不透明度)
    }
}
