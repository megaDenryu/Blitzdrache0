//! @explain 高さ場の高さlistで、格子点を指す番号。
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct 格子点の番号(usize);
impl M不変Data for 格子点の番号 {}
impl MValueObject for 格子点の番号 {}
impl 格子点の番号 {
    pub(crate) fn new(番号: usize) -> Self {
        Self(番号)
    }
    pub(crate) fn 添字(&self) -> usize {
        self.0
    }
}
