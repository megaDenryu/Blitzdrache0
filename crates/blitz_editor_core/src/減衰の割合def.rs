//! 減衰の割合: 影響半径の中の点が、中心の効果のうちどれだけを受けるか。

use blitz_design::{MValueObject, M不変Data};

/// 減衰の割合とは、影響半径の中の点が、中心の効果のうちどれだけを受けるかを表す、0以上1以下の倍精度の割合のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 減衰の割合(f64);

impl M不変Data for 減衰の割合 {}
impl MValueObject for 減衰の割合 {}

impl 減衰の割合 {
    /// 割合が0以上1以下であることを確かめて作る。満たさなければ(非数を含む)無い。
    pub fn from割合(割合: f64) -> Option<Self> {
        (0.0..=1.0).contains(&割合).then_some(Self(割合))
    }

    /// 割合の値。
    pub fn 値(&self) -> f64 {
        self.0
    }
}
