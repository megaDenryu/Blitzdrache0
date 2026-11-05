//! 段の閾値とは、判定の段の境目を決める1つの数のことである。数が閾値以下なら A であり、境目は閾値の1.5倍と2倍に引く。
//! 1.5倍の比べは、小数を使わず `2n <= 3t` の整数で行う。行数は閾値が100、型の分量は指標ごとに別の閾値を持つ。どの指標の閾値かは、閾値を持つ側が決める。

use super::判定の段def::判定の段;

#[derive(Debug, Clone, Copy)]
pub struct 段の閾値(usize);

impl 段の閾値 {
    pub const fn new(閾値: usize) -> Self {
        Self(閾値)
    }

    pub const fn 値(self) -> usize {
        self.0
    }

    /// 数が閾値に対してどの段かを決める。
    pub const fn 段を決める(self, 数: usize) -> 判定の段 {
        if 数 <= self.値() {
            判定の段::A判定
        } else if 数.saturating_mul(2) <= self.値().saturating_mul(3) {
            判定の段::B判定
        } else if 数 <= self.値().saturating_mul(2) {
            判定の段::C判定
        } else {
            判定の段::D判定
        }
    }
}
