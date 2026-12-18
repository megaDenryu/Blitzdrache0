//! @explain @contract 再生中の欄の名前: 再生中のゲームが見せる物の中の、見せる欄の名前。層4が所有する文字列の値であり、世界実行の見せる欄の名前を層4へ持ち込まない。
//! 名前が空でないことは、ゲームの答えの側(世界実行の見せる欄の名前)が確認する。この型は確認せず、持ち運ぶ。

use blitz_design::{MValueObject, M不変Data};

/// @explain 再生中の欄の名前とは、再生中のゲームが見せる物の中の、見せる欄を指す、所有する文字列のことである。見出しも、この名前から作る。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 再生中の欄の名前(String);

impl M不変Data for 再生中の欄の名前 {}
impl MValueObject for 再生中の欄の名前 {}

impl 再生中の欄の名前 {
    pub fn from文字列(名前: String) -> Self {
        Self(名前)
    }

    /// @explain 表示と照合に使う名前。
    pub fn 名前(&self) -> &str {
        &self.0
    }
}
