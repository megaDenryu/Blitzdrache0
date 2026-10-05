use std::time::Duration;

/// UIが求める次の描画の時期。待ち方(待機型か連続描画か)は呼び出し側が決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 再描画の要求 {
    /// 次の描画を求めていない。
    要求なし,
    /// すぐに次の描画を求めている。
    直ちに描画する,
    /// この描画を終えてから、この長さだけ待った後の描画を求めている。
    待ってから描画する(Duration),
}

impl 再描画の要求 {
    // eguiは待ち時間の`Duration::MAX`で要求なしを、ゼロで直ちにを表す。その約束をここで1回だけ型へ写す。
    pub(super) fn eguiの待ち時間から作る(待ち時間: Duration) -> Self {
        if 待ち時間 == Duration::MAX {
            Self::要求なし
        } else if 待ち時間.is_zero() {
            Self::直ちに描画する
        } else {
            Self::待ってから描画する(待ち時間)
        }
    }
}
