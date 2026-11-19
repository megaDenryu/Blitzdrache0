//! 道路の番号: チャンクの道路Listの中で道路1本を指す、先頭を0とする番号。道路を削除すると後ろの道路の番号が1つ前へ詰まる。

use blitz_design::{MValueObject, M不変Data};

/// 道路の番号とは、チャンクの道路Listの中の道路1本を、先頭を0として数えた番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct 道路の番号(usize);

impl M不変Data for 道路の番号 {}
impl MValueObject for 道路の番号 {}

impl 道路の番号 {
    /// 一覧の中の添字から作る。
    pub const fn new(添字: usize) -> Self {
        Self(添字)
    }

    /// 一覧の中の添字。
    pub fn 添字(&self) -> usize {
        self.0
    }
}
