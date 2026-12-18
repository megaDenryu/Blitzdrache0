use std::time::Duration;

use blitz_design::{MValueObject, M不変Data};

/// @contract 再描画の要求が待つ、ゼロより長くDuration::MAXより短い時間。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 有限の待ち時間 {
    長さ: Duration,
}

impl M不変Data for 有限の待ち時間 {}
impl MValueObject for 有限の待ち時間 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 有限の待ち時間Error {
    /// @explain 長さがゼロであり、待たずに描く要求に当たる。
    #[error("待ち時間がゼロである(直ちに描く要求は 再描画の要求::直ちに で表す)")]
    ゼロの待ち時間,
    /// @external 長さがDuration::MAXであり、eguiが要求なしを表す値に当たる。
    #[error("待ち時間がDuration::MAXである(eguiはこの値で要求なしを表す)")]
    最大の待ち時間,
}

impl M不変Data for 有限の待ち時間Error {}
impl MValueObject for 有限の待ち時間Error {}

impl 有限の待ち時間 {
    /// @explain @contract ゼロとDuration::MAXを拒んで有限の待ち時間を作る。
    pub fn try_new(長さ: Duration) -> Result<Self, 有限の待ち時間Error> {
        if 長さ.is_zero() {
            return Err(有限の待ち時間Error::ゼロの待ち時間);
        }
        if 長さ == Duration::MAX {
            return Err(有限の待ち時間Error::最大の待ち時間);
        }
        Ok(Self { 長さ })
    }

    /// @explain @purpose 待つ長さを返す。待機型のイベントループが次に起きる時刻を決めるために読む。
    pub fn 長さ(self) -> Duration {
        self.長さ
    }

    #[must_use]
    pub fn 短い方を選ぶ(self, 他方: Self) -> Self {
        if 他方.長さ < self.長さ { 他方 } else { self }
    }
}
