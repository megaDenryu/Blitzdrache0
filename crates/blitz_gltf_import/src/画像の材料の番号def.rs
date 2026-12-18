//! @explain 画像の材料の番号: 画像の材料の列の中の添字のことである。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct 画像の材料の番号(usize);

impl M不変Data for 画像の材料の番号 {}
impl MValueObject for 画像の材料の番号 {}

impl 画像の材料の番号 {
    pub(crate) fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    pub(crate) fn 添字(&self) -> usize {
        self.0
    }
}
