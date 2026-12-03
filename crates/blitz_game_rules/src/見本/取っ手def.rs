//! 取っ手: 見本のゲームの物の型。扉の部分木の中に置き、扉の入れ子のゲームの物の欄が受け取る。

use blitz_design::M不変Data;
use blitz_game_derive::ゲームの物の型;

use super::札;

/// 取っ手とは、見本のゲームの物の型であり、札を1つ受け取る物のことである。
#[derive(Debug, Clone, ゲームの物の型)]
#[不変の識別子("見本/取っ手")]
pub struct 取っ手 {
    札: 札,
}

impl M不変Data for 取っ手 {}

impl 取っ手 {
    /// 取っ手に付けた札。
    pub fn 札(&self) -> &札 {
        &self.札
    }
}
