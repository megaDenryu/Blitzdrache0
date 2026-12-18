//! @explain CPU側フレーム時間の移動平均(指数移動平均、判断34)。stdのみで完結する。

use std::time::Instant;

const 平滑化係数: f64 = 0.1;

pub(super) struct フレーム時間計測 {
    直前時刻: Instant,
    移動平均ミリ秒: f64,
}

impl フレーム時間計測 {
    pub(super) fn new() -> Self {
        Self {
            直前時刻: Instant::now(), 移動平均ミリ秒: 0.0
        }
    }

    /// @explain 前回呼び出しからの経過時間を移動平均へ反映する。
    pub(super) fn 記録する(&mut self) {
        let 今 = Instant::now();
        let 経過ミリ秒 = 今.duration_since(self.直前時刻).as_secs_f64() * 1000.0;
        self.直前時刻 = 今;
        self.移動平均ミリ秒 += (経過ミリ秒 - self.移動平均ミリ秒) * 平滑化係数;
    }

    /// @explain 直近のフレーム時間の移動平均(ミリ秒)。
    pub(super) fn 移動平均ミリ秒(&self) -> f64 {
        self.移動平均ミリ秒
    }
}
