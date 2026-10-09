//! 道路点の番号: 道路1本の制御点の列の中で制御点1つを指す、先頭を0とする番号。点を削除すると後ろの点の番号が1つ前へ詰まる。

use blitz_design::{MValueObject, M不変Data};

/// 道路点の番号とは、道路1本の制御点の列の中の制御点1つを、先頭を0として数えた番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct 道路点の番号(usize);

impl M不変Data for 道路点の番号 {}
impl MValueObject for 道路点の番号 {}

impl 道路点の番号 {
    /// 制御点の列の中の添字から作る。
    pub const fn 生成する(添字: usize) -> Self {
        Self(添字)
    }

    /// 制御点の列の中の添字。
    pub fn 添字(&self) -> usize {
        self.0
    }
}
