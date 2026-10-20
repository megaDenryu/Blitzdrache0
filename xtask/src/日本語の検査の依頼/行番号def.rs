//! 行番号: ファイルの中の行を1から数えた番号。Gemini が `<ファイル>:<行>` の形で書く行と、原文を探して見つけた行の両方を表す。
//!
//! 0を持てない型にするのは、人とエディターが読む行番号が1から始まり、0の行は無いためである。原文の行を並べた添字(0から数える)との行き来はこの型のメソッドだけが行う。

use std::fmt;
use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

/// 1から数えた行の番号。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 行番号(NonZeroUsize);

impl 行番号 {
    /// 10進の数字だけの表記を読む。数字でないか0なら無し。
    pub(crate) fn parse表記(表記: &str) -> Option<Self> {
        表記.trim().parse::<NonZeroUsize>().ok().map(Self)
    }

    /// 原文の行を並べた添字(0から数える)に当たる行。
    pub(crate) fn from添字(添字: usize) -> Self {
        Self(NonZeroUsize::MIN.saturating_add(添字))
    }

    /// この行と相手の行の間の行数。
    pub(crate) fn calc距離(self, 相手: Self) -> usize {
        self.0.get().abs_diff(相手.0.get())
    }

    /// この行の前後に行数ずつ広げた範囲の、原文の行を並べた添字。
    pub(crate) fn 前後の添字の範囲(self, 行数: usize) -> RangeInclusive<usize> {
        let 添字 = self.0.get() - 1;
        添字.saturating_sub(行数)..=添字.saturating_add(行数)
    }
}

impl fmt::Display for 行番号 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
