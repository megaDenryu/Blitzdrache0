//! @explain @rejected 編集する画像の中の位置。画像の左上の角から右と下へ数えた画素の数であり、区画の左上の角を指す。
//! 横と縦は同じ型の値が並ぶため、位置の引数のコンストラクタにせず、既定の値(左上の角)から`with横`と`with縦`で置き換えて作る。

use blitz_design::{MValueObject, M不変Data};

/// @explain 画像の左上の角から右と下へ数えた画素の位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct 編集する画像の中の位置 {
    横: u32,
    縦: u32,
}

impl M不変Data for 編集する画像の中の位置 {}
impl MValueObject for 編集する画像の中の位置 {}

impl 編集する画像の中の位置 {
    #[must_use]
    pub fn with横(self, 横: u32) -> Self {
        Self { 横, ..self }
    }

    #[must_use]
    pub fn with縦(self, 縦: u32) -> Self {
        Self { 縦, ..self }
    }

    pub fn 横(self) -> u32 {
        self.横
    }

    pub fn 縦(self) -> u32 {
        self.縦
    }
}
