//! @explain 0から始まる番号。

/// @explain 一覧の中の位置を指す、0から始まる番号。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 見せる番号(usize);

impl blitz_design::M不変Data for 見せる番号 {}
impl blitz_design::MValueObject for 見せる番号 {}

impl 見せる番号 {
    pub fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    pub fn 添字(self) -> usize {
        self.0
    }
}
