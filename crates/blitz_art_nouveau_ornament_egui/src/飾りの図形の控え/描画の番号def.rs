//! 描画の番号。

use blitz_design::{MValueObject, M不変Data};

/// 描画の番号とは、飾りの図形をどの描画で求めたかを区別する値のことである。
/// 描画ごとに `次` で進めた番号を、その描画で求める図形の操作へ渡す。控えは、前に受けた番号と違う番号を受けたときに、前の描画で使われなかった図形を捨てる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画の番号 {
    値: u64,
}

impl M不変Data for 描画の番号 {}
impl MValueObject for 描画の番号 {}

impl Default for 描画の番号 {
    fn default() -> Self {
        Self::new()
    }
}

impl 描画の番号 {
    /// 最初の描画の番号を作る。
    pub fn new() -> Self {
        Self { 値: 0 }
    }

    /// 次の描画の番号。
    #[must_use]
    pub fn 次(self) -> Self {
        Self { 値: self.値.wrapping_add(1) }
    }
}
