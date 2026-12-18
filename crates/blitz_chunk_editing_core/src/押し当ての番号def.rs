//! @purpose 押し当ての列の番号を、格子点の番号と別の値で持つ。
use blitz_design::{MValueObject, M不変Data};

/// @explain 押し当ての番号とは、ドラッグで受け付けた押し当てを、最初を0として数える番号である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct 押し当ての番号(usize);
impl M不変Data for 押し当ての番号 {}
impl MValueObject for 押し当ての番号 {}
impl 押し当ての番号 {
    /// @explain 押し当ての列の番号から作る。
    pub fn new(番号: usize) -> Self {
        Self(番号)
    }
    /// @explain 押し当ての列の中の添字。
    pub fn 添字(&self) -> usize {
        self.0
    }
}
