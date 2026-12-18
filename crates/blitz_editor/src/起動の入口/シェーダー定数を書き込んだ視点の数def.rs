//! @explain @purpose シェーダー定数を書き込んだ視点の数: 開発用の起動が描いた後の材料から読む、そのフレームでレンダラーが視点のシェーダー定数を書き込んだ視点の数。
//! 3Dの絵に関係しない操作だけが起きたあいだ、この数が0であること(性能の要求4)を確認できるようにする。

use blitz_design::{M不変Data, M観測結果};

/// @explain シェーダー定数を書き込んだ視点の数とは、1つのフレームでレンダラーが視点のシェーダー定数を書き込んだ視点の数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct シェーダー定数を書き込んだ視点の数 {
    数: u32,
}

impl M不変Data for シェーダー定数を書き込んだ視点の数 {}
impl M観測結果 for シェーダー定数を書き込んだ視点の数 {}

impl シェーダー定数を書き込んだ視点の数 {
    pub(crate) fn from数(数: u32) -> Self {
        Self { 数 }
    }

    pub fn 数(self) -> u32 {
        self.数
    }
}
