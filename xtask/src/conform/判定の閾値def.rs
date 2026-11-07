//! 判定の閾値とは、健康診断の判定の境目を決める1つの数のことである。数が閾値以下ならA判定であり、境目は閾値の1.5倍と2倍に置く。
//! 1.5倍の比べは、小数を使わず `2n <= 3t` の整数で行う。行数は閾値が100、型の分量は指標ごとに別の閾値を持つ。どの指標の閾値かは、閾値を持つ側が決める。

use super::健康診断の判定def::健康診断の判定;

#[derive(Debug, Clone, Copy)]
pub struct 判定の閾値(usize);

impl 判定の閾値 {
    pub const fn from境目の数(境目の数: usize) -> Self {
        Self(境目の数)
    }

    pub const fn 値(self) -> usize {
        self.0
    }

    /// 数が閾値に対してどの判定かを判定する。
    pub const fn 数を判定する(self, 数: usize) -> 健康診断の判定 {
        if 数 <= self.値() {
            健康診断の判定::A判定
        } else if 数.saturating_mul(2) <= self.値().saturating_mul(3) {
            健康診断の判定::B判定
        } else if 数 <= self.値().saturating_mul(2) {
            健康診断の判定::C判定
        } else {
            健康診断の判定::D判定
        }
    }
}
