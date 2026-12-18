//! @explain @contract @purpose その構図が継ぎ目の判定へ課す強さ。受け取るのは構図だけ、返すのはどの判定をどの形で課すかである。
//!
//! 箱の植生が全距離区分へ影を落とす検証用地形世界では、どの境界にも影があり内側の勾配も大きい。
//! そのため、距離区分の成立を影の画素で見て、輝度段差を内側の勾配と比べる。

use super::継ぎ目を見る構図;

impl 継ぎ目を見る構図 {
    pub(in crate::距離区分の影の継ぎ目) fn 明示の境界を要るか(self) -> bool {
        match self {
            Self::検証用地形世界 => false,
        }
    }

    /// @explain @contract 輝度段差を距離区分の内側の勾配と比べるか。偽なら段差の実測だけを残し、判定は課さない。
    pub(in crate::距離区分の影の継ぎ目) fn 内側の勾配と比べるか(self) -> bool {
        match self {
            Self::検証用地形世界 => true,
        }
    }

    pub(in crate::距離区分の影の継ぎ目) fn 影の画素で四区分の成立を見るか(self) -> bool {
        match self {
            Self::検証用地形世界 => true,
        }
    }
}
