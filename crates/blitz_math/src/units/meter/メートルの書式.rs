//! @explain @purpose `メートル` の書式のトレイト(`LowerExp`)の実装。
//! 注意: `#[inline(always)]` を付けるのは、最適化なしの構築(`opt-level = 0`)でもゼロコストを保つためである。理由の全文は親の meter.rs の冒頭にある。

use std::fmt;

use super::メートル;

/// @purpose 計器と報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for メートル {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}
