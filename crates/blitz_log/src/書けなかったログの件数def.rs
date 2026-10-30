use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub(crate) struct 書けなかったログの件数(AtomicU64);

impl 書けなかったログの件数 {
    pub(crate) fn take通知する件数(&self) -> Self {
        Self(AtomicU64::new(self.0.swap(0, Ordering::Relaxed)))
    }

    pub(crate) fn 通知する件数を戻す(&self, 通知: Self) {
        self.加算する(通知.0.into_inner());
    }

    pub(crate) fn 失敗を数えて通知する件数を戻す(&self, 通知: Self) {
        self.加算する(通知.0.into_inner().saturating_add(1));
    }

    pub(crate) fn 零か(&self) -> bool {
        self.0.load(Ordering::Relaxed) == 0
    }

    fn 加算する(&self, 件数: u64) {
        // 上限に達しても0へ戻らないよう、加算と復元を同じ飽和演算にする。
        let _ = self.0.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |現在| Some(現在.saturating_add(件数)));
    }
}

impl std::fmt::Display for 書けなかったログの件数 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き先, "{}", self.0.load(Ordering::Relaxed))
    }
}
