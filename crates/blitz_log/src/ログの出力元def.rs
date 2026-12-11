use std::time::{SystemTime, SystemTimeError};

use crate::{ログを出した場所, 協定世界時からの時差, 地域の時刻};

/// ログを出した場所と、1件ごとの時刻を読む時計と、その時刻の地域の時差を読む関数。
#[derive(Clone)]
pub struct ログの出力元 {
    場所: ログを出した場所,
    時刻を読む関数: fn() -> SystemTime,
    時差を読む関数: fn(SystemTime) -> 協定世界時からの時差,
}

impl ログの出力元 {
    /// 呼び出し元（コンポジションルート）が選んだ場所と時計と時差の読み方を受け取る。
    pub fn new(場所: ログを出した場所, 時刻を読む関数: fn() -> SystemTime, 時差を読む関数: fn(SystemTime) -> 協定世界時からの時差) -> Self {
        Self {
            場所, 時刻を読む関数, 時差を読む関数
        }
    }

    #[must_use]
    pub(crate) fn with場所(&self, 場所: ログを出した場所) -> Self {
        Self::new(場所, self.時刻を読む関数, self.時差を読む関数)
    }

    pub(crate) fn 場所(&self) -> &ログを出した場所 {
        &self.場所
    }

    pub(crate) fn try_今の地域の時刻(&self) -> Result<地域の時刻, SystemTimeError> {
        self.try_地域の時刻((self.時刻を読む関数)())
    }

    pub(crate) fn try_地域の時刻(&self, 時刻: SystemTime) -> Result<地域の時刻, SystemTimeError> {
        地域の時刻::try_from時刻と時差(時刻, (self.時差を読む関数)(時刻))
    }
}
