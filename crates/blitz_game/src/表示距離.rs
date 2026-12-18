//! @explain @purpose 表示距離の決定: 前の描画の表示距離の状態遷移が1描画に1度観測として返す、表示距離とその判定の対。
//! 状態の正本ではなく、エンジンのカメラへ渡す距離と計器の判定を外へ渡すために導いた値であるため `M観測結果` を名乗る。

use blitz_design::{MValueObject, M不変Data, M観測結果};
use blitz_math::メートル;

use crate::遮蔽の判定の選択肢::遮蔽の判定;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 表示距離の決定 {
    表示距離: メートル,
    判定: 遮蔽の判定,
}

impl M不変Data for 表示距離の決定 {}
impl MValueObject for 表示距離の決定 {}
impl M観測結果 for 表示距離の決定 {}

impl 表示距離の決定 {
    pub(crate) fn new(表示距離: メートル, 判定: 遮蔽の判定) -> Self {
        Self { 表示距離, 判定 }
    }

    /// @contract @explain エンジンのカメラへ渡す距離。理想距離を越えず、表示距離の下限を割らない。
    pub fn 表示距離(&self) -> メートル {
        self.表示距離
    }

    pub fn 判定(&self) -> 遮蔽の判定 {
        self.判定
    }
}
