//! 扉の開く幅: 見本のコンポーネント `扉の動き` の欄の型。目録では長さの欄になる。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 扉の開く幅とは、見本の扉が開くときに横へ動く長さのことである。既定値は1メートルである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 扉の開く幅(メートル);

impl M不変Data for 扉の開く幅 {}
impl MValueObject for 扉の開く幅 {}

impl Default for 扉の開く幅 {
    fn default() -> Self {
        Self(メートル::new(1.0))
    }
}

impl 扉の開く幅 {
    /// 長さ。
    pub fn メートル(&self) -> メートル {
        self.0
    }
}

#[cfg(feature = "editor")]
impl blitz_game_catalog::目録に書く欄の型 for 扉の開く幅 {
    fn 欄の値の記述() -> blitz_game_catalog::欄の値の記述 {
        let 既定値 = blitz_game_catalog::コンポーネントの欄の長さ::try_fromメートル(f64::from(Self::default().メートル().値())).unwrap_or_else(|理由| panic!("扉の開く幅の既定値は有限の長さである(有限でないのはバグである): {理由}"));
        blitz_game_catalog::欄の値の記述::長さ(blitz_game_catalog::数の欄の記述::from既定値(既定値))
    }
}
