//! 札: 見本のゲームのコンポーネント。文・選択肢・番号の値の種類の欄を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_derive::ゲームのコンポーネント;

use super::{札の文, 札の番号, 札の色};

/// 札とは、見本の扉や取っ手に付ける、文と色と番号を書いた札のことである。
#[derive(Debug, Clone, PartialEq, ゲームのコンポーネント)]
#[不変の識別子("見本/札")]
pub struct 札 {
    文: 札の文,
    色: 札の色,
    #[範囲(上限 = 99)]
    番号: 札の番号,
}

impl M不変Data for 札 {}
impl MValueObject for 札 {}

impl 札 {
    /// 札に書く文。
    pub fn 文(&self) -> &札の文 {
        &self.文
    }

    /// 札を塗る色。
    pub fn 色(&self) -> 札の色 {
        self.色
    }

    /// 札に書く番号。
    pub fn 番号(&self) -> 札の番号 {
        self.番号
    }
}
