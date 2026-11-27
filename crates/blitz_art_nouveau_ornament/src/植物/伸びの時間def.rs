//! 伸びの時間。

use blitz_design::M不変Data;

use crate::補間と乱数::補間::値を割合に収める;

/// 伸びの時間とは、1本の茎が伸び始める時刻と、伸び切るまでの時間のことである。時刻の単位は「基準の長さぶんの茎が伸びる時間」である。
#[derive(Debug, Clone, Copy)]
pub(super) struct 伸びの時間 {
    開始時刻: f64,
    伸びる時間: f64,
}

impl M不変Data for 伸びの時間 {}

impl 伸びの時間 {
    /// 開始時刻と伸びる時間から作る。
    pub(super) const fn from開始時刻と伸びる時間(開始時刻: f64, 伸びる時間: f64) -> Self {
        Self { 開始時刻, 伸びる時間 }
    }

    /// 時刻での伸び(0〜1)。
    pub(super) fn calc伸び(&self, 時刻: f64) -> f64 {
        値を割合に収める((時刻 - self.開始時刻) / self.伸びる時間)
    }

    /// 先端が茎の上の位置(0〜1)に届く時刻。
    pub(super) fn calc届く時刻(&self, 位置: f64) -> f64 {
        self.開始時刻 + self.伸びる時間 * 位置
    }

    /// 伸び切る時刻。
    pub(super) fn calc終わる時刻(&self) -> f64 {
        self.開始時刻 + self.伸びる時間
    }
}
