use std::sync::atomic::{AtomicU64, Ordering};

use crate::通知するログの件数def::通知するログの件数;

#[derive(Default)]
pub(crate) struct 書けなかったログの件数(AtomicU64);

impl 書けなかったログの件数 {
    pub(crate) fn take通知する件数(&self) -> 通知するログの件数 {
        通知するログの件数::from値(self.0.swap(0, Ordering::Relaxed))
    }

    pub(crate) fn 通知する件数を戻す(&self, 通知: 通知するログの件数) {
        self.加算する(通知.値());
    }

    pub(crate) fn 失敗を数えて通知する件数を戻す(&self, 通知: 通知するログの件数) {
        self.加算する(通知.値().saturating_add(1));
    }

    fn 加算する(&self, 件数: u64) {
        // @purpose 上限に達しても0へ戻らないよう、加算と復元を同じ飽和演算にする。
        let _ = self.0.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |現在| Some(現在.saturating_add(件数)));
    }
}

impl std::fmt::Display for 書けなかったログの件数 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き先, "{}", self.0.load(Ordering::Relaxed))
    }
}
