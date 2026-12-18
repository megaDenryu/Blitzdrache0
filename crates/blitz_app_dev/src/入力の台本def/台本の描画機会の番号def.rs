//! @purpose @explain 台本の描画機会の番号: 台本の行に書いた、キーの操作を与える描画機会の番号。本体の描画機会の番号は外から作れないため、台本の側の番号として持ち、本体の番号と比べるときだけ生値を読む。

use blitz_design::{MValueObject, M不変Data};
use blitz_running_world::描画機会の番号;

/// @explain @coupled 台本の描画機会の番号とは、台本の行に書いた、キーの操作を与える描画機会の番号のことである。起動の最初の描画機会の番号を0から数える本体の番号と同じ数え方である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 台本の描画機会の番号(u64);

impl M不変Data for 台本の描画機会の番号 {}
impl MValueObject for 台本の描画機会の番号 {}

impl 台本の描画機会の番号 {
    pub(super) fn from番号(番号: u64) -> Self {
        Self(番号)
    }

    /// @contract @explain 本体の描画機会の番号がこの番号に達していて、この描画機会までに与えるか。本体の番号の生値を読むのは、この比較だけである。
    pub(super) fn この描画機会までに与えるか(self, 描画機会の番号: 描画機会の番号) -> bool {
        self.0 <= 描画機会の番号.境界用の生値()
    }
}
