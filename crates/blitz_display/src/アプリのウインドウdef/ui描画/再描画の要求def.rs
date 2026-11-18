use std::time::Duration;

use blitz_design::{MValueObject, M不変Data};

use super::有限の待ち時間def::{有限の待ち時間, 有限の待ち時間Error};

/// UIが求める次の描画の時期。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 再描画の要求 {
    /// 次の描画を求めない。
    要求なし,
    /// 直ちに次の描画を求める。
    直ちに,
    /// 有限の待ち時間の後に次の描画を求める。
    待つ(有限の待ち時間),
}

impl M不変Data for 再描画の要求 {}
impl MValueObject for 再描画の要求 {}

impl 再描画の要求 {
    // eguiは要求なしをDuration::MAX、直ちにをゼロで表す。この2つの特別な値を、この境界で選択肢へ写す。
    pub(in crate::アプリのウインドウdef) fn from_eguiの待ち時間(待ち時間: Duration) -> Self {
        match 有限の待ち時間::try_new(待ち時間) {
            Ok(有限) => Self::待つ(有限),
            Err(有限の待ち時間Error::ゼロの待ち時間) => Self::直ちに,
            Err(有限の待ち時間Error::最大の待ち時間) => Self::要求なし,
        }
    }

    /// 2つの要求のうち早い方の要求を返し、片方が `要求なし` なら他方をそのまま返す。
    #[must_use]
    pub fn 早い方を選ぶ(self, 他方: Self) -> Self {
        match (self, 他方) {
            (Self::直ちに, _) | (_, Self::直ちに) => Self::直ちに,
            (Self::待つ(左), Self::待つ(右)) => Self::待つ(左.短い方を選ぶ(右)),
            (Self::待つ(待ち時間), Self::要求なし) | (Self::要求なし, Self::待つ(待ち時間)) => Self::待つ(待ち時間),
            (Self::要求なし, Self::要求なし) => Self::要求なし,
        }
    }
}
