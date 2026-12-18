//! @purpose @contract 地域の時刻。ログの各行・ログのファイルの名前・ブリッツランチャーの最後に開いた日時を、利用者の手元の時計と同じ時刻で見せるために使う。
//!
//! 時刻には必ず協定世界時からの時差を添える。夏時間の切り替えやPCの地域の設定の変更があっても、表記から同じ瞬間を1つに決められるようにするためである。
//! 並べ替えは表記でなく、持っている経過秒で行う(時差が違う表記どうしは、文字列の順と時刻の順が一致しない)。

use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};

use crate::協定世界時からの時差;
use crate::暦の日時def::暦の日時;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 地域の時刻 {
    経過秒: u64,          // 協定世界時の1970年1月1日0時0分0秒からの経過秒。瞬間そのもの
    地域の時計: 暦の日時, // 経過秒に時差を足した、地域の時計の日時
    時差: 協定世界時からの時差,
}

impl 地域の時刻 {
    /// @explain 1970年1月1日からの経過秒と時差から作る。時差を足すと暦の範囲を外れるときは、時差0の協定世界時で表す。
    pub fn from経過秒と時差(経過秒: u64, 時差: 協定世界時からの時差) -> Self {
        match 経過秒.checked_add_signed(時差.秒()) {
            Some(地域の通算秒) => Self {
                経過秒,
                地域の時計: 暦の日時::from通算秒(地域の通算秒),
                時差,
            },
            None => Self {
                経過秒,
                地域の時計: 暦の日時::from通算秒(経過秒),
                時差: 協定世界時からの時差::zero(),
            },
        }
    }

    /// @explain 呼び出し側の時計の時刻と時差から作る。時計が1970年より前なら失敗する。
    pub fn try_from時刻と時差(時刻: SystemTime, 時差: 協定世界時からの時差) -> Result<Self, SystemTimeError> {
        Ok(Self::from経過秒と時差(時刻.duration_since(UNIX_EPOCH)?.as_secs(), 時差))
    }

    /// @explain ログのファイルの名前の時刻の部分(`yyyyMMdd-HHmmss+hhmm`)を読む。時差の無い古い名前(`yyyyMMdd-HHmmss`)は、協定世界時で書いた名前として読む。
    pub(crate) fn parse名前の文字列(文字列: &str) -> Option<Self> {
        let 地域の時計 = 暦の日時::parse文字列(文字列.get(..15)?)?;
        let 時差 = match 文字列.get(15..)? {
            "" => 協定世界時からの時差::zero(),
            時差の文字列 => 協定世界時からの時差::parse名前の文字列(時差の文字列)?,
        };
        let 経過秒 = 地域の時計.通算秒().checked_add_signed(時差.秒().checked_neg()?)?;
        Some(Self { 経過秒, 地域の時計, 時差 })
    }

    pub(crate) fn 経過秒(&self) -> u64 {
        self.経過秒
    }

    /// @explain ファイルの名前に使う`yyyyMMdd-HHmmss+hhmm`の形で表す。
    pub(crate) fn 名前の文字列(&self) -> String {
        format!("{}{}", self.地域の時計.文字列(), self.時差.名前の文字列())
    }

    /// @explain 人が読む`2026-12-11 22:12:23 +09:00`の形で表す。
    pub fn 表示の文字列(&self) -> String {
        format!("{} {}", self.地域の時計.表示の文字列(), self.時差.表示の文字列())
    }
}
