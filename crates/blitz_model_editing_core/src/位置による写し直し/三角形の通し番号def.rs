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
}
