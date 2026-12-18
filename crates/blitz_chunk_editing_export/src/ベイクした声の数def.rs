//! @proof @purpose @explain @see ベイクした声の数: 1回のベイクで、波形を読んでベイクした声と、前回のベイクから持ち越した声の件数。
//! 呼び出し側(エディターの再生)がログの行に出し、変わっていない声をベイクし直していないことを、利用者が実機で読み取れるようにする。
//! 参照: `_doc/設計/再生中の声の差し替えの実装の設計.md` の5.2・5.3

use blitz_design::M不変Data;

/// @proof ベイクした声の数とは、1回のベイクで、波形を読んでベイクした声の件数と、前回のベイクから持ち越した声の件数の組のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ベイクした声の数 {
    読んでベイクした件数: usize,
    持ち越した件数: usize,
}

impl M不変Data for ベイクした声の数 {}

impl ベイクした声の数 {
    // @explain @purpose @rejected 2つの件数は、名前の付いたメソッドで1つずつ置き換える(同じ型の件数を位置の引数で渡すと、取り違えを型が止めないため)。
    #[must_use]
    pub(crate) fn with読んでベイクした件数(self, 読んでベイクした件数: usize) -> Self {
        Self { 読んでベイクした件数, ..self }
    }

    #[must_use]
    pub(crate) fn with持ち越した件数(self, 持ち越した件数: usize) -> Self {
        Self { 持ち越した件数, ..self }
    }

    pub fn 読んでベイクした件数(&self) -> usize {
        self.読んでベイクした件数
    }

    pub fn 持ち越した件数(&self) -> usize {
        self.持ち越した件数
    }
}
