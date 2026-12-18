//! @explain 茎や軸の左右と、器官が巻く向き。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 左右 {
    /// @explain @external JS の -1 に当たる左側。
    左,
    /// @explain @external JS の 1 に当たる右側。
    右,
}

impl M不変Data for 左右 {}
impl MValueObject for 左右 {}

impl 左右 {
    /// @explain 左を -1、右を 1 で表す。
    pub const fn 符号(self) -> f64 {
        match self {
            Self::左 => -1.0,
            Self::右 => 1.0,
        }
    }

    pub(super) const fn 反対側(self) -> Self {
        match self {
            Self::左 => Self::右,
            Self::右 => Self::左,
        }
    }
}
