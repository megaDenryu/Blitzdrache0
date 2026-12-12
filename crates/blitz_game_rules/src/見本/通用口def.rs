//! 開閉できる trait を実装するゲームの物の型の見本。

use blitz_design::M不変Data;
use blitz_game_derive::ゲームの物の型;

use super::{扉の動き, 開閉できる};

/// 通用口とは、扉の動きを持ち、開閉できるゲームの物のことである。
#[derive(Debug, Clone, ゲームの物の型)]
#[不変の識別子("見本/通用口")]
#[実装するtrait(super::開閉できる)]
pub struct 通用口 {
    動き: 扉の動き,
}

impl 開閉できる for 通用口 {}
impl M不変Data for 通用口 {}

impl 通用口 {
    /// 扉の動き。
    pub fn 動き(&self) -> &扉の動き {
        &self.動き
    }
}
