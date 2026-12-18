//! @explain 減衰の割合: 影響半径の中の点が、中心の効果のうちどれだけを受けるか。

use blitz_design::{MValueObject, M不変Data};

/// @contract @explain 減衰の割合とは、影響半径の中の点が、中心の効果のうちどれだけを受けるかを表す、0以上1以下の倍精度の割合のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 減衰の割合(f64);

impl M不変Data for 減衰の割合 {}
impl MValueObject for 減衰の割合 {}

impl 減衰の割合 {
    /// @explain 割合が0以上1以下であることを確認して作る。満たさなければ(非数を含む)無い。
    pub fn from割合(割合: f64) -> Option<Self> {
        (0.0..=1.0).contains(&割合).then_some(Self(割合))
    }

    // @contract 0以上1以下と分かっている値から作る。減衰の形が、半径に対する距離の比から計算した値に使う。前提: 値は0以上1以下である(どの形の式も、0以上1未満の比からこの範囲の値を出す)。
    pub(crate) fn from0以上1以下の値(値: f64) -> Self {
        Self(値)
    }

    pub fn 値(&self) -> f64 {
        self.0
    }
}
