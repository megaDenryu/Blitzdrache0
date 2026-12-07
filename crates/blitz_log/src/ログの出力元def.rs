use std::time::SystemTime;

use crate::ログを出した場所;

/// ログを出した場所と、1件ごとの時刻を読む時計。
#[derive(Clone)]
pub struct ログの出力元 {
    場所: ログを出した場所,
    時刻を読む関数: fn() -> SystemTime,
}

impl ログの出力元 {
    /// 呼び出し元（コンポジションルート）が選んだ場所と時計を受け取る。
    pub fn new(場所: ログを出した場所, 時刻を読む関数: fn() -> SystemTime) -> Self {
        Self { 場所, 時刻を読む関数 }
    }

    #[must_use]
    pub(crate) fn with場所(&self, 場所: ログを出した場所) -> Self {
        Self::new(場所, self.時刻を読む関数)
    }

    pub(crate) fn 場所(&self) -> &ログを出した場所 {
        &self.場所
    }

    pub(crate) fn 時刻(&self) -> SystemTime {
        (self.時刻を読む関数)()
    }
}
