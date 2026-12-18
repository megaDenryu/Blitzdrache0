//! @explain 球の格子の点: 球の頂点のうち、極でない点の、経度の比と緯度の比の組。

use blitz_design::{MValueObject, M不変Data};

use crate::{周の比, 既約分数};

/// @explain @contract 球の格子の点とは、球の極でない頂点の、経度の比(周の比)と緯度の比(南の極を0・北の極を1とした既約分数)の組のことである。緯度の比は0より大きく1より小さい。範囲は作るときに確認するので、極の2つ目の表現は作れない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 球の格子の点 {
    経度の比: 周の比,
    緯度の比: 既約分数,
}

impl M不変Data for 球の格子の点 {}
impl MValueObject for 球の格子の点 {}

impl 球の格子の点 {
    /// @explain @contract 経度の比と緯度の比から作る。緯度の比が0以下か1以上なら、極であり格子の点ではないので None を返す。
    pub fn try_new(経度の比: 周の比, 緯度の比: 既約分数) -> Option<Self> {
        (既約分数::値0 < 緯度の比 && 緯度の比 < 既約分数::値1).then_some(Self { 経度の比, 緯度の比 })
    }

    pub fn 経度の比(&self) -> 周の比 {
        self.経度の比
    }

    /// @contract 緯度の比。0より大きく1より小さい。
    pub fn 緯度の比(&self) -> 既約分数 {
        self.緯度の比
    }
}
