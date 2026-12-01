//! 開いているファイルの履歴で取り消せる操作の件数。

use blitz_design::{M不変Data, M観測結果};

/// 取り消せる件数とは、開いているファイルの履歴から取り消せる操作の数のことである。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 取り消せる件数(usize);

impl M不変Data for 取り消せる件数 {}
impl M観測結果 for 取り消せる件数 {}

impl 取り消せる件数 {
    pub(super) fn from履歴の件数(件数: usize) -> Self {
        Self(件数)
    }

    /// 取り消せる操作が1件増えたときの件数。値の上限に達していれば無い。
    pub fn calc1件増やした件数(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}
