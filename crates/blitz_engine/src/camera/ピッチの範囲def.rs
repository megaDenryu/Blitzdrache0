//! ピッチの範囲: カメラの見下ろす角を収める、空でない閉区間。
use blitz_math::ラジアン;
use std::ops::RangeInclusive;

/// ピッチの範囲とは、下限が上限以下であり、両端が有限である、カメラのピッチの閉区間のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ピッチの範囲 {
    下限: ラジアン,
    上限: ラジアン,
}

impl ピッチの範囲 {
    /// 空の範囲と無限大の端を拒み、両端を含む範囲を作る。非数の端は空の範囲として拒む。
    pub fn try_new(範囲: RangeInclusive<ラジアン>) -> Result<Self, super::ピッチの範囲の生成Error> {
        if 範囲.is_empty() {
            return Err(super::ピッチの範囲の生成Error::空の範囲);
        }
        if !範囲.start().値().is_finite() || !範囲.end().値().is_finite() {
            return Err(super::ピッチの範囲の生成Error::無限大の端);
        }
        Ok(Self {
            下限: *範囲.start(), 上限: *範囲.end()
        })
    }
    /// 候補が下限より小さければ下限、上限より大きければ上限を返す。
    pub fn 収める(&self, 候補: ラジアン) -> ラジアン {
        if 候補 < self.下限 {
            self.下限
        } else if 候補 > self.上限 {
            self.上限
        } else {
            候補
        }
    }
    /// 角が下限以上かつ上限以下か。
    pub fn 含むか(&self, 角: ラジアン) -> bool {
        self.下限 <= 角 && 角 <= self.上限
    }
    /// 範囲の上限。
    pub fn 上限(&self) -> ラジアン {
        self.上限
    }
}
