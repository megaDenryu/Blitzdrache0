//! @contract @purpose 編集する画像の識別子。レンダラーが登録のたびに1つずつ進めて発行する番号であり、外した後も同じ番号を発行し直さない。
//! 発行し直さないのは、外した画像の番号を持ち続けた呼び出し側が、後から登録した別の画像を書き換えないためである。
//! 次に発行する識別子の持ち方と、使い切ったときに断ることは、レンダラーの編集する画像の登録簿が持ち、この型は値と順序と次の値だけを持つ。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @explain レンダラーへ登録した編集する画像1枚を名指す識別子。既定の値は、最初に発行する番号0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct 編集する画像の識別子 {
    番号: u64,
}

impl M不変Data for 編集する画像の識別子 {}
impl MValueObject for 編集する画像の識別子 {}
impl MEntityIdentifier for 編集する画像の識別子 {}

impl 編集する画像の識別子 {
    /// @purpose 発行した順の番号。表示と失敗の文にだけ使う。
    pub fn 番号(self) -> u64 {
        self.番号
    }

    /// @contract この識別子の次に発行する識別子。番号が上限に達していれば`None`を返す。
    pub(crate) fn calc次の識別子(self) -> Option<Self> {
        self.番号.checked_add(1).map(|番号| Self { 番号 })
    }
}
