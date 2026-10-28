//! 章の並びの中の章の位置。章の並びが探したときにだけ作れ、その並びの中の章を指す。位置を章の並びの外へ漏らさないためである。

/// 章の位置とは、章の並びの中の章の、先頭から0で数えた位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 章の位置 {
    添字: usize,
}

impl 章の位置 {
    pub(super) fn new(添字: usize) -> Self {
        Self { 添字 }
    }

    pub(super) fn 添字(self) -> usize {
        self.添字
    }
}
