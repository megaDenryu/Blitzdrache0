//! ノードの番号: ノードの材料の列の中の添字のことである。親を指すために使う。

use blitz_design::{MValueObject, M不変Data};

/// ノードの番号とは、ノードの材料の列の中の添字のことである。親を指すために使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ノードの番号(usize);

impl M不変Data for ノードの番号 {}
impl MValueObject for ノードの番号 {}

impl ノードの番号 {
    /// 列の中の添字から作る。
    pub(crate) fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// 列の中の添字。
    pub(crate) fn 添字(&self) -> usize {
        self.0
    }
}
