//! 面の順と扇の順を保つ、補間する三角形の番号。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 三角形の通し番号(usize);

impl M不変Data for 三角形の通し番号 {}
impl MValueObject for 三角形の通し番号 {}

impl 三角形の通し番号 {
    pub(super) fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    // 三角形を作った順の添字。三角形の通し番号から、その三角形を作った元の面を参照するときに使う。
    pub(super) fn 添字(self) -> usize {
        self.0
    }
}
