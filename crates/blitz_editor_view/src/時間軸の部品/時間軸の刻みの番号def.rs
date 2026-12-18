//! @explain @contract 時間軸の刻みの番号: 時間軸の刻みが時刻と時間差を数える、先頭(時刻0)を0番とした刻みの番号。先頭より前の時間差の番号は負になる。

use blitz_design::{MValueObject, M不変Data};

/// @explain 時間軸の刻みの番号とは、時間軸の刻みで数えた、時刻か時間差が何刻み目かの整数のことである。先頭の時刻が0番である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 時間軸の刻みの番号(i64);

impl M不変Data for 時間軸の刻みの番号 {}
impl MValueObject for 時間軸の刻みの番号 {}

impl 時間軸の刻みの番号 {
    pub const fn from整数(整数: i64) -> Self {
        Self(整数)
    }

    pub const fn 整数(self) -> i64 {
        self.0
    }

    /// @explain @contract 次の番号。整数の範囲を超える分は端へ寄せる。
    #[must_use]
    pub const fn calc次の番号(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    /// @explain @contract 前の番号。整数の範囲を超える分は端へ寄せる。
    #[must_use]
    pub const fn calc前の番号(self) -> Self {
        Self(self.0.saturating_sub(1))
    }
}
