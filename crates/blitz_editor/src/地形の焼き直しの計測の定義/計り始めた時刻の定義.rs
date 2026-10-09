//! 計り始めた時刻: 地形の焼き直しの計測が1つの区間の所要時間を測るために、区間の始めに読んだ時計の値。
//!
//! 計測の工程で時計を読むのはこの型の `今から計り始める` と `経過時間を読む` だけである。工程が時計の読み方を知らずに済み、時刻の取り方の境界を1か所に閉じるためである。

use std::time::{Duration, Instant};

use blitz_design::{MValueObject, M不変Data};

/// 計り始めた時刻とは、1つの区間の所要時間を測るために、区間の始めに読んだ時計の値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 計り始めた時刻(Instant);

impl M不変Data for 計り始めた時刻 {}
impl MValueObject for 計り始めた時刻 {}

impl 計り始めた時刻 {
    /// 今の時刻を読んで区間を測り始める。
    pub(crate) fn 今から計り始める() -> Self {
        Self(Instant::now())
    }

    /// 呼び出し側が先に読んだ時刻から区間を測り始める。区間の始めがイベントループの出来事を受けた時刻であるときに使う。
    pub(crate) fn 時刻から計り始める(時刻: Instant) -> Self {
        Self(時刻)
    }

    /// 計り始めてから今までの所要時間。
    pub(crate) fn 経過時間を読む(&self) -> Duration {
        self.0.elapsed()
    }
}
