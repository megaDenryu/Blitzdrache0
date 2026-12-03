//! 扉の開く角度: 見本のコンポーネント `扉の動き` の欄の型。目録では角度の欄になる。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::ラジアン;

/// 扉の開く角度とは、見本の扉が閉じた向きから開いた向きまで回る角度のことである。既定値は90度である。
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
    /// 角度。
    pub fn ラジアン(&self) -> ラジアン {
        self.0
    }
}

#[cfg(feature = "editor")]
impl blitz_game_catalog::目録に書く欄の型 for 扉の開く角度 {
    fn 欄の値の記述() -> blitz_game_catalog::欄の値の記述 {
        let 既定値 = blitz_game_catalog::コンポーネントの欄の角度::try_fromラジアン(f64::from(Self::default().ラジアン().値())).unwrap_or_else(|理由| panic!("扉の開く角度の既定値は有限の角度である(有限でないのはバグである): {理由}"));
        blitz_game_catalog::欄の値の記述::角度(blitz_game_catalog::数の欄の記述::from既定値(既定値))
    }
}
