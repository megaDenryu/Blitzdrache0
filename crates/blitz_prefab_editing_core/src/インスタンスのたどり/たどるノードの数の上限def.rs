//! @purpose @explain たどるノードの数の上限: インスタンスのたどりが、1回のたどりでたどるノードの数を抑える上限。入れ子のインスタンスはノードを掛け算で増やすので、上限が無いとたどりの費用が1つのプレハブのノードの数の上限で抑えられない。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract @purpose @see たどるノードの数の上限とは、1回のたどりでたどるノード(出現の中の形を持つゲームオブジェクトと、たどったインスタンス)の数の上限のことである。既定の値は 65,536 である。仮の値であり測った値ではなく、1つのプレハブのノードの数の上限(設計正本の判断4の不変条件6)と同じ数にした。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct たどるノードの数の上限(usize);

impl M不変Data for たどるノードの数の上限 {}
impl MValueObject for たどるノードの数の上限 {}

impl Default for たどるノードの数の上限 {
    fn default() -> Self {
        Self(65_536)
    }
}

impl たどるノードの数の上限 {
    pub fn 数(self) -> usize {
        self.0
    }
}
