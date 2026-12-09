//! 台詞の識別子: 会話の1行を指す、変わらない値。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 台詞の識別子とは、会話の1行を指す、64ビットの値のことである。人物の識別子・話者・文から導き、行の位置を使わないので、ベイクし直しても行を足しても、同じ行の識別子は変わらない。文字列で書くときは、16桁の小文字の16進数で書く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 台詞の識別子 {
    値: u64,
}

impl M不変Data for 台詞の識別子 {}
impl MValueObject for 台詞の識別子 {}

impl 台詞の識別子 {
    /// 導いた64ビットの値から作る。導き方は、導く側が持つ。
    pub fn from導いた値(値: u64) -> Self {
        Self { 値 }
    }

    /// 64ビットの値。
    pub fn 値(&self) -> u64 {
        self.値
    }
}

impl fmt::Display for 台詞の識別子 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{:016x}", self.値)
    }
}
