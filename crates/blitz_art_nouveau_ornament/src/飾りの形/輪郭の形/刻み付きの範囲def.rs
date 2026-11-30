//! 刻み付きの範囲。

use blitz_design::{MValueObject, M不変Data};

/// 刻み付きの範囲とは、下端から上端までの値を、下端から刻みの整数倍だけ離れた値に限る範囲のことである。この範囲は、設定のスライダーの範囲と刻みになり、保存ファイルから読み込んだ値を範囲の中へ収める規則にもなる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 刻み付きの範囲 {
    下端: f64,
    上端: f64,
    刻み: f64,
}

impl M不変Data for 刻み付きの範囲 {}
impl MValueObject for 刻み付きの範囲 {}

impl 刻み付きの範囲 {
    /// 下端と上端と刻みから作る。範囲の定数を書くための関数であり、刻みが正でないか下端が上端以上なら、定数を評価する時点で止まる。
    pub(super) const fn from下端と上端と刻み(下端: f64, 上端: f64, 刻み: f64) -> Self {
        assert!(刻み > 0.0 && 下端 < 上端, "刻み付きの範囲では、刻みは正であり、下端は上端より小さくなければならない");
        Self { 下端, 上端, 刻み }
    }

    /// 選べる値の下端。
    pub const fn 下端(&self) -> f64 {
        self.下端
    }

    /// 選べる値の上端。
    pub const fn 上端(&self) -> f64 {
        self.上端
    }

    /// 選べる値の間隔。
    pub const fn 刻み(&self) -> f64 {
        self.刻み
    }

    /// 値を、範囲の中の、下端から刻みの整数倍の値へ収めた値。範囲の外の値は近い端へ寄せ、刻みの間の値は近い刻みへ丸める。大小を比べられない値(非数)は下端にする。
    pub fn calc範囲内に収めて刻みに合わせた値(&self, 値: f64) -> f64 {
        if 値.is_nan() {
            return self.下端;
        }
        let 刻みの数 = ((値.clamp(self.下端, self.上端) - self.下端) / self.刻み).round();
        (self.下端 + 刻みの数 * self.刻み).min(self.上端)
    }
}
