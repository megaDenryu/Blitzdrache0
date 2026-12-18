//! @explain @purpose @contract 1以上の固定刻みの本数。担当するのは「何刻みに1回か」の本数を0を作れない形で1つ持つことだけである。
//! 固定刻みの番号がこの本数の倍数かを答えるときの引数であり、世界実行の周期の間隔がこの値を保持する。
//!
//! 固定刻みの番号と同じ場所に置くのは、倍数の判定が固定刻みの番号のメソッドであり、時間進行の配線が世界実行の型を取り込む向きを
//! 作らないためである。その描画で進める刻みの本数(`進める刻み数`)とは別の量であり、0を許すかどうかも違う。
//! 生の本数へ戻すのは、固定刻みの番号の倍数の判定の1か所だけである。

use std::num::NonZeroU64;

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct 正の刻みの本数(NonZeroU64);

impl M不変Data for 正の刻みの本数 {}
impl MValueObject for 正の刻みの本数 {}

impl 正の刻みの本数 {
    /// @purpose テストが周期の間隔を`const`で組むために作る。
    #[cfg(test)]
    pub(crate) const fn new(本数: NonZeroU64) -> Self {
        Self(本数)
    }

    /// @explain @contract 境界向けの生値取り出し。固定刻みの番号の倍数の判定にだけ使う。
    pub(super) fn 本数(self) -> u64 {
        self.0.get()
    }
}
