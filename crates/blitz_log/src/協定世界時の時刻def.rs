//! @explain @purpose @coupled 協定世界時の時刻。受け取るのは呼び出し側の時計か1970年1月1日0時0分0秒からの経過秒、返すのは`yyyyMMdd-HHmmss`かISO 8601の文字列である。
//!
//! 暦の変換と書式は`暦の日時`が持ち、この型は時差0の時計として包む。地域の時刻と異なり、OSの地域の設定を読まないので、
//! xtaskのコード健康診断のログのように、どのPCで書いても同じ表記が要る道具が使う。

use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};

use crate::暦の日時def::暦の日時;

/// @explain @coupled UTCの年月日と時分秒。暦の変換と書式をxtaskと共有する。
pub struct 協定世界時の時刻(暦の日時);

impl 協定世界時の時刻 {
    /// @explain 呼び出し側の時計をUTCへ変換する。時計が1970年より前なら失敗する。
    pub fn try_from時刻(時刻: SystemTime) -> Result<Self, SystemTimeError> {
        let 経過 = 時刻.duration_since(UNIX_EPOCH)?;
        Ok(Self::from経過秒(経過.as_secs()))
    }

    /// @explain 1970年1月1日からの経過秒をUTCへ変換する。
    pub fn from経過秒(経過秒: u64) -> Self {
        Self(暦の日時::from通算秒(経過秒))
    }

    /// @external ISO 8601 の UTC の形(`2026-12-05T12:34:56Z`)で表す。
    pub fn iso8601(&self) -> String {
        format!("{}Z", self.0.iso8601の日時())
    }

    /// @explain yyyyMMdd-HHmmssの形で表す。
    pub fn 文字列(&self) -> String {
        self.0.文字列()
    }
}
