//! @explain 座標軸の保存の形。x・y・z のどれかを、軸の名前で持つ。

use blitz_editor_core::座標軸;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) enum 座標軸素データ {
    X,
    Y,
    Z,
}

impl 座標軸素データ {
    pub(super) fn from座標軸(軸: 座標軸) -> Self {
        match 軸 {
            座標軸::X => Self::X,
            座標軸::Y => Self::Y,
            座標軸::Z => Self::Z,
        }
    }

    pub(super) fn to座標軸(&self) -> 座標軸 {
        match self {
            Self::X => 座標軸::X,
            Self::Y => 座標軸::Y,
            Self::Z => 座標軸::Z,
        }
    }
}
