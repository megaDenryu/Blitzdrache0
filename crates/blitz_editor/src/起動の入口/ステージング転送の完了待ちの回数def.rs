//! @explain 地面を映す呼び出しの直前と直後に読んだ累計の差。開発用の起動が描いた後に行う読み戻しの待ちを含まない。

use blitz_design::{M不変Data, M観測結果};

/// @explain ステージング転送の完了待ちの回数とは、レンダラーが地面を映しているあいだにステージング転送の完了を待った回数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ステージング転送の完了待ちの回数 {
    回数: u64,
}

impl M不変Data for ステージング転送の完了待ちの回数 {}
impl M観測結果 for ステージング転送の完了待ちの回数 {}

impl ステージング転送の完了待ちの回数 {
    pub(crate) fn from回数(回数: u64) -> Self {
        Self { 回数 }
    }

    pub fn 回数(self) -> u64 {
        self.回数
    }
}
