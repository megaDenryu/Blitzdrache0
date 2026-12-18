//! @explain 台詞の識別子: 会話の1行を指す、変わらない値。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::台詞の識別子のparseError;

const 桁数: usize = 16;

/// @explain @contract 台詞の識別子とは、会話の1行を指す、64ビットの値のことである。人物の識別子・話者・文から導き、行の位置を使わないので、ベイクし直しても行を足しても、同じ行の識別子は変わらない。文字列で書くときは、16桁の小文字の16進数で書く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 台詞の識別子 {
    値: u64,
}

impl M不変Data for 台詞の識別子 {}
impl MValueObject for 台詞の識別子 {}

impl 台詞の識別子 {
    /// @explain 導いた64ビットの値から作る。導き方は、導く側が持つ。
    pub fn from導いた値(値: u64) -> Self {
        Self { 値 }
    }

    pub fn 値(&self) -> u64 {
        self.値
    }

    /// @explain @contract @coupled 16桁の小文字の16進数で書いた文字列から読む。`list-dialogue` が出す値と同じ書き方である。桁数が違うか、大文字の16進数を含むか、16進数でない文字を含めば断る。
    pub fn try_parse16桁の16進文字列(文字列: &str) -> Result<Self, 台詞の識別子のparseError> {
        let 文字数 = 文字列.chars().count();
        if 文字数 != 桁数 {
            return Err(台詞の識別子のparseError::桁数が違う { 桁数: 文字数 });
        }
        let mut 値: u64 = 0;
        for 文字 in 文字列.chars() {
            let 桁 = 文字.to_digit(16).filter(|_| !文字.is_ascii_uppercase()).ok_or(台詞の識別子のparseError::小文字の16進数でない文字 { 文字 })?;
            値 = (値 << 4) | u64::from(桁);
        }
        Ok(Self::from導いた値(値))
    }
}

impl fmt::Display for 台詞の識別子 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{:016x}", self.値)
    }
}
