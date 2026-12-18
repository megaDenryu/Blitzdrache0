//! @explain 札の番号: 見本のコンポーネント `札` の欄の型。目録では番号の欄になる。

use blitz_design::{MValueObject, M不変Data};

/// @explain 札の番号とは、見本の札に書く0から始まる番号のことである。既定値は0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct 札の番号(u32);

impl M不変Data for 札の番号 {}
impl MValueObject for 札の番号 {}

impl 札の番号 {
    pub fn 番号(&self) -> u32 {
        self.0
    }
}

#[cfg(feature = "editor")]
impl blitz_game_catalog::目録に書く欄の型 for 札の番号 {
    fn 欄の値の宣言() -> blitz_game_catalog::欄の値の宣言 {
        blitz_game_catalog::欄の値の宣言::番号(Self::default().番号())
    }
}
