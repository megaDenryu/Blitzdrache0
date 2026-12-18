//! @explain @purpose `メートル` の等値と大小の比較のトレイト(`PartialEq`・`PartialOrd`)の実装。
//! 注意: `#[inline(always)]` を付けるのは、最適化なしの構築(`opt-level = 0`)でもゼロコストを保つためである。理由の全文は親の meter.rs の冒頭にある。

use std::cmp::Ordering;

use super::メートル;

impl PartialEq for メートル {
    #[inline(always)]
    fn eq(&self, 右辺: &Self) -> bool {
        self.0 == 右辺.0
    }
}

impl PartialOrd for メートル {
    #[inline(always)]
    fn partial_cmp(&self, 右辺: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&右辺.0)
    }

    #[inline(always)]
    fn lt(&self, 右辺: &Self) -> bool {
        self.0 < 右辺.0
    }

    #[inline(always)]
    fn le(&self, 右辺: &Self) -> bool {
        self.0 <= 右辺.0
    }

    #[inline(always)]
    fn gt(&self, 右辺: &Self) -> bool {
        self.0 > 右辺.0
    }

    #[inline(always)]
    fn ge(&self, 右辺: &Self) -> bool {
        self.0 >= 右辺.0
    }
}
