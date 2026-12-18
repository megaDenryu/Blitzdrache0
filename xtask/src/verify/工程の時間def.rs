//! @explain @purpose @contract 工程の時間とは、段や全体の1回の走りについて、始まった時刻・終わった時刻・かかった時間を合わせて持つ値のことである。
//!
//! かかった時間は単調な時計(`Instant`)で測る。壁の時計は合わせ直されて戻ることがあり、差が負になりうるためである。
//! 始まりと終わりの時刻は壁の時計(`SystemTime`)で持ち、履歴の行へ UNIX エポックからのミリ秒で書く。
//! 裏で走る段は、子を起動した時点が始まりで、子が終わった時点が終わりである。順番が来て待ち始めた時点ではない。

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy)]
pub struct 計測の始まり {
    壁時計: SystemTime,
    単調時計: Instant,
}

#[derive(Clone, Copy)]
pub struct 計測の終わり {
    壁時計: SystemTime,
    単調時計: Instant,
}

#[derive(Clone, Copy)]
pub struct 工程の時間 {
    開始: SystemTime,
    終了: SystemTime,
    所要時間: Duration,
}

impl 計測の始まり {
    pub fn fromいま() -> Self {
        Self {
            壁時計: SystemTime::now(),
            単調時計: Instant::now(),
        }
    }

    pub fn 終わりまでの時間(self, 終わり: 計測の終わり) -> 工程の時間 {
        工程の時間 {
            開始: self.壁時計,
            終了: 終わり.壁時計,
            所要時間: 終わり.単調時計.saturating_duration_since(self.単調時計),
        }
    }
}

impl 計測の終わり {
    pub fn fromいま() -> Self {
        Self {
            壁時計: SystemTime::now(),
            単調時計: Instant::now(),
        }
    }
}

impl 工程の時間 {
    pub fn 開始(&self) -> SystemTime {
        self.開始
    }

    pub fn ミリ秒(&self) -> u64 {
        u64::try_from(self.所要時間.as_millis()).unwrap_or(u64::MAX)
    }

    pub fn 開始のエポックミリ秒(&self) -> Option<u64> {
        エポックからのミリ秒(self.開始)
    }

    pub fn 終了のエポックミリ秒(&self) -> Option<u64> {
        エポックからのミリ秒(self.終了)
    }

    /// @contract ログへ出す1行。読む側が探す行ではなく、足すだけの行である。
    pub fn 告げる行(&self, 表示: &str) -> String {
        format!("[xtask] {表示} の時間: {}ms", self.ミリ秒())
    }
}

/// @explain 時計がエポックより前を指しているときは答えを持たない。
fn エポックからのミリ秒(時刻: SystemTime) -> Option<u64> {
    let 経過 = 時刻.duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(経過.as_millis()).ok()
}
