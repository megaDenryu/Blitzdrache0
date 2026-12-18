//! @explain @purpose 束縛した材質の世代: 材質資源表と、そのフレームが束縛した資源表世代の組。作業領域の充填と1フレームに1回の書き込みは、2つを必ず一緒に読むため、1つの値で運ぶ。
//! 別々に運ぶと、束縛した世代と別の表を組み合わせる取り違えを型が止めず、呼ぶ所ごとに2つを並べて渡すことになる。

use crate::error::材質資源表Error;
use crate::vulkan::材質資源表::{世代内材質引き当て, 大域材質ID, 材質資源表, 資源表世代ID, 資源表世代の束縛};

/// @explain 材質資源表と、そのフレームが束縛した資源表世代の組。材質IDを、その世代の中の位置と材質変種キーへ引き当てる。
#[derive(Clone, Copy)]
pub(in crate::renderer) struct 束縛した材質の世代<'a> {
    材質資源表: &'a 材質資源表, // 材質IDを世代の中の位置へ写す表
    束縛: 資源表世代の束縛,     // そのフレームが束縛した世代
}

impl<'a> 束縛した材質の世代<'a> {
    pub(in crate::renderer) fn new(材質資源表: &'a 材質資源表, 束縛: 資源表世代の束縛) -> Self {
        Self { 材質資源表, 束縛 }
    }

    /// @explain @contract 材質IDを、束縛した世代の中の位置と材質変種キーへ引き当てる。世代の一致は材質資源表が確認する。
    pub(in crate::renderer) fn try_世代の中の材質の割り当てを参照する(&self, 材質id: 大域材質ID) -> Result<世代内材質引き当て, 材質資源表Error> {
        self.材質資源表.try_束縛した世代で材質を引き当てる(self.束縛, 材質id)
    }

    pub(in crate::renderer) fn 材質資源表(&self) -> &'a 材質資源表 {
        self.材質資源表
    }

    pub(in crate::renderer) fn 世代id(&self) -> 資源表世代ID {
        self.束縛.世代id
    }
}
