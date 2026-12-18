//! @explain @contract @see @external 協定世界時からの時差。OSの地域の設定から読み、`+0900`(ファイルの名前)と`+09:00`(人が読む表記)の形で書く。
//!
//! OSの地域の設定を読むのは`from_osの地域の設定`の1か所だけであり、時刻を読む時計と同じく、コンポジションルートがこの関数を選んで渡す。
//! OSのAPIを呼ぶにはunsafeが要るため、unsafeを持たないこのクレートは`time`のクレートを通して読む(参照: README「利用ライブラリ」time)。
//! 時差は分の単位で持つ。Windowsの地域の設定は分の単位であり、ファイルの名前の`+hhmm`も分までしか書けないためである。
//! OSが時差を答えられないとき(1970年より前の時刻、Linuxで複数のスレッドが動いているときなど)は、時差0の協定世界時で書く。時刻と時差の組は同じ瞬間を正しく表すので、誤った時刻にはならない。

use std::time::{SystemTime, UNIX_EPOCH};

// @contract 時差の大きさの上限。ファイルの名前から読んだ時差は、24時間未満だけを受け付ける。
const 一日の分数: u16 = 1440;

/// @explain 協定世界時から、地域の時計がどれだけ進んでいるか。東は正、西は負である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 協定世界時からの時差 {
    分: i16,
}

impl 協定世界時からの時差 {
    pub fn zero() -> Self {
        Self { 分: 0 }
    }

    /// @explain その時刻にOSの地域の設定が使っていた時差を読む(夏時間の地域では時刻ごとに違う)。OSが答えられないときは時差0にし、表記の`+00:00`で協定世界時と分かるようにする。
    pub fn from_osの地域の設定(時刻: SystemTime) -> Self {
        時刻
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|経過| i64::try_from(経過.as_secs()).ok())
            .and_then(|経過秒| time::OffsetDateTime::from_unix_timestamp(経過秒).ok())
            .and_then(|協定世界時| time::UtcOffset::local_offset_at(協定世界時).ok())
            .map_or_else(Self::zero, |時差| Self { 分: 時差.whole_minutes() })
    }

    /// @contract `+0900`・`-0530`の形を読む。往復して同じ表記になるものだけを受け付ける。
    pub(crate) fn parse名前の文字列(文字列: &str) -> Option<Self> {
        let 字 = 文字列.as_bytes();
        if 字.len() != 5 || !字[1..].iter().all(u8::is_ascii_digit) {
            return None;
        }
        let 時 = 文字列.get(1..3)?.parse::<u16>().ok()?;
        let 分 = 文字列.get(3..5)?.parse::<u16>().ok()?;
        let 大きさ = 時.checked_mul(60)?.checked_add(分)?;
        if 分 >= 60 || 大きさ >= 一日の分数 {
            return None;
        }
        let 大きさ = i16::try_from(大きさ).ok()?;
        let 候補 = match 字[0] {
            b'+' => Self { 分: 大きさ },
            b'-' => Self { 分: -大きさ },
            _ => return None,
        };
        (候補.名前の文字列() == 文字列).then_some(候補)
    }

    pub(crate) fn 秒(self) -> i64 {
        i64::from(self.分) * 60
    }

    /// @contract `+0900`の形で表す。ファイルの名前に使える字だけで書く。
    pub(crate) fn 名前の文字列(self) -> String {
        let (符号, 時, 分) = self.符号と時と分();
        format!("{符号}{時:02}{分:02}")
    }

    /// @explain `+09:00`の形で表す。
    pub(crate) fn 表示の文字列(self) -> String {
        let (符号, 時, 分) = self.符号と時と分();
        format!("{符号}{時:02}:{分:02}")
    }

    fn 符号と時と分(self) -> (char, u16, u16) {
        let 符号 = if self.分 < 0 { '-' } else { '+' };
        let 大きさ = self.分.unsigned_abs();
        (符号, 大きさ / 60, 大きさ % 60)
    }
}
