//! @explain 再生の選択肢の位置: 選択肢のメニューの一覧の何番目の選択肢かを指す値。
use blitz_design::{MValueObject, M不変Data};

/// @proof @purpose 再生の選択肢の位置とは、選択肢のメニューの一覧(`再生の操作の表示` の選択肢の一覧)で、先頭を0番目として数えた選択肢の位置のことである。
/// 再生の操作が名前でなく位置を運ぶのは、画面から求めた操作が Copy であり、文字列を持てないためである。層6は、位置を今の一覧の名前へ解く。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 再生の選択肢の位置(usize);
impl M不変Data for 再生の選択肢の位置 {}
impl MValueObject for 再生の選択肢の位置 {}
impl 再生の選択肢の位置 {
    /// @explain 位置は、先頭を0番目とした一覧の番号を受ける。
    pub const fn from番号(番号: usize) -> Self {
        Self(番号)
    }
    /// @explain 先頭を0番目とした、一覧の番号。
    pub const fn 番号(self) -> usize {
        self.0
    }
}
