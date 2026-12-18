//! @explain 扉の開く角度: 見本のコンポーネント `扉の動き` の欄の型。目録では角度の欄になる。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::ラジアン;

/// @explain 扉の開く角度とは、見本の扉が閉じた向きから開いた向きまで回る角度のことである。既定値は90度である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 扉の開く角度(ラジアン);

impl M不変Data for 扉の開く角度 {}
impl MValueObject for 扉の開く角度 {}

impl Default for 扉の開く角度 {
    fn default() -> Self {
        Self(ラジアン::度から(90.0))
    }
}

impl 扉の開く角度 {
    pub fn ラジアン(&self) -> ラジアン {
        self.0
    }
}

#[cfg(feature = "editor")]
impl blitz_game_catalog::目録に書く欄の型 for 扉の開く角度 {
    fn 欄の値の宣言() -> blitz_game_catalog::欄の値の宣言 {
        blitz_game_catalog::欄の値の宣言::角度(f64::from(Self::default().ラジアン().値()))
    }
}
