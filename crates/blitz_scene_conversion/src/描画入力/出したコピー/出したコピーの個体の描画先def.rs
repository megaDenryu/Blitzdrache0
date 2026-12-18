//! @explain @purpose 出したコピーの1つの個体が、描画束の中のどの描画対象のどの個体として描かれるかを表す。束の番号は描画束を追加する側が持つので、ここには無い。

use blitz_render::描画対象の添字;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 出したコピーの個体の描画先 {
    描画対象: 描画対象の添字,
    個体添字: u32, // 描画対象の個体変換列の中での個体の位置
}

impl blitz_design::M不変Data for 出したコピーの個体の描画先 {}
impl blitz_design::MValueObject for 出したコピーの個体の描画先 {}

impl 出したコピーの個体の描画先 {
    pub(super) fn new(描画対象: 描画対象の添字, 個体添字: u32) -> Self {
        Self { 描画対象, 個体添字 }
    }

    pub fn 描画対象(&self) -> 描画対象の添字 {
        self.描画対象
    }

    pub fn 個体添字(&self) -> u32 {
        self.個体添字
    }
}
