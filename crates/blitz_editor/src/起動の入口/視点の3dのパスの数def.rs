//! 1フレームで1つの視点の3Dの絵を描くために走らせたパスの数。

use std::fmt::{self, Display};

use blitz_design::{M不変Data, M観測結果};

/// 視点の3Dのパスの数とは、1フレームで1つの視点の3Dの絵を描くために走らせたパスの本数のことである。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 視点の3Dのパスの数(u32);

impl M不変Data for 視点の3Dのパスの数 {}
impl M観測結果 for 視点の3Dのパスの数 {}

impl 視点の3Dのパスの数 {
    pub(crate) const fn zero() -> Self {
        Self(0)
    }

    pub(crate) fn fromレンダラーの報告の数(数: u32) -> Self {
        Self(数)
    }

    /// 視点の3Dのパスが0本だったか。
    pub fn ゼロか(self) -> bool {
        self == Self::zero()
    }
}

impl Display for 視点の3Dのパスの数 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, 書き手)
    }
}
