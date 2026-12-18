//! @explain 骨の番号を付けた関節1つ。

use super::骨の番号def::骨の番号;
use crate::asset::ジョイント;

/// @explain 番号付きの関節とは、骨の番号と、その骨の関節(親の添字・逆バインド行列・バインド時の姿勢)の組のことである。骨格の実行用の形を作る関数へ渡す材料である。構築後は値が変わらない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 番号付きの関節 {
    骨の番号: 骨の番号,
    ジョイント: ジョイント,
}

impl 番号付きの関節 {
    pub const fn new(骨の番号: 骨の番号, ジョイント: ジョイント) -> Self {
        Self { 骨の番号, ジョイント }
    }

    pub const fn 骨の番号(&self) -> 骨の番号 {
        self.骨の番号
    }

    pub const fn ジョイント(&self) -> ジョイント {
        self.ジョイント
    }
}
