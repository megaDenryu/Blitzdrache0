//! 編集する画像の識別子。レンダラーが登録のたびに1つずつ進めて発行する番号であり、外した後も同じ番号を発行し直さない。
//! 発行し直さないのは、外した画像の番号を持ち続けた呼び出し側が、後から登録した別の画像を書き換えないためである。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// レンダラーへ登録した編集する画像1枚を名指す識別子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 編集する画像の識別子 {
    番号: u64,
}

impl M不変Data for 編集する画像の識別子 {}
impl MValueObject for 編集する画像の識別子 {}
impl MEntityIdentifier for 編集する画像の識別子 {}

impl 編集する画像の識別子 {
    pub(crate) const fn from番号(番号: u64) -> Self {
        Self { 番号 }
    }

    /// 発行した順の番号。表示と失敗の文にだけ使う。
    pub fn 番号(self) -> u64 {
        self.番号
    }
}
