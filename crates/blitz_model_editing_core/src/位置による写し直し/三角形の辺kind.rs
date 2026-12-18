//! @explain 三角形の3辺を、角の順序を保って区別する値。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 三角形の辺Kind {
    第1から第2,
    第2から第3,
    第3から第1,
}

impl M不変Data for 三角形の辺Kind {}
impl MValueObject for 三角形の辺Kind {}

impl 三角形の辺Kind {
    pub(super) fn 始点の角の添字(self) -> usize {
        match self {
            Self::第1から第2 => 0,
            Self::第2から第3 => 1,
            Self::第3から第1 => 2,
        }
    }

    pub(super) fn 終点の角の添字(self) -> usize {
        match self {
            Self::第1から第2 => 1,
            Self::第2から第3 => 2,
            Self::第3から第1 => 0,
        }
    }
}
