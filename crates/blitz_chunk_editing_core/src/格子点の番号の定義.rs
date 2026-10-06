//! 高さ場の高さの並びで、格子点を指す番号。
use blitz_design::{M不変データ, M値オブジェクト};

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct 格子点の番号(usize);
impl M不変データ for 格子点の番号 {}
impl M値オブジェクト for 格子点の番号 {}
impl 格子点の番号 {
    pub(crate) fn 生成する(番号: usize) -> Self {
        Self(番号)
    }
    pub(crate) fn 添字(&self) -> usize {
        self.0
    }
}
