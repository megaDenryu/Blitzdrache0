//! @explain 札の文: 見本のコンポーネント `札` の欄の型。目録では文の欄になる。

use blitz_design::{MValueObject, M不変Data};

/// @explain 札の文とは、見本の札に書く文のことである。既定値は空の文である。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 札の文(String);

impl M不変Data for 札の文 {}
impl MValueObject for 札の文 {}

impl 札の文 {
    pub fn 文(&self) -> &str {
        &self.0
    }
}

#[cfg(feature = "editor")]
impl blitz_game_catalog::目録に書く欄の型 for 札の文 {
    fn 欄の値の宣言() -> blitz_game_catalog::欄の値の宣言 {
        blitz_game_catalog::欄の値の宣言::文(Self::default().文().to_owned())
    }
}
