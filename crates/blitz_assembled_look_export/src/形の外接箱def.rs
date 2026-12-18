//! @explain @purpose @contract 形の外接箱: 見た目のプレハブの形の頂点を全部囲む、軸に揃えた箱。報告に出し、建物外形カタログの外接箱と照合するためにだけ使う。
//! 座標は、見た目のプレハブの根の空間の、東・上・南の成分(メートル)である。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

/// @explain 形の外接箱とは、見た目のプレハブの形の頂点を全部囲む、軸に揃えた箱の、最小の角と最大の角のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 形の外接箱 {
    最小: [f32; 3],
    最大: [f32; 3],
}

impl M不変Data for 形の外接箱 {}
impl MValueObject for 形の外接箱 {}

impl 形の外接箱 {
    /// @explain 点1つだけを囲む箱。
    pub(crate) fn from点(点: 位置<ローカル>) -> Self {
        let 成分 = 点.境界用xyz配列();
        Self { 最小: 成分, 最大: 成分 }
    }

    #[must_use]
    pub(crate) fn with点を含めた(self, 点: 位置<ローカル>) -> Self {
        self.with箱を合わせた(&Self::from点(点))
    }

    #[must_use]
    pub(crate) fn with箱を合わせた(self, 他: &Self) -> Self {
        Self {
            最小: [self.最小[0].min(他.最小[0]), self.最小[1].min(他.最小[1]), self.最小[2].min(他.最小[2])],
            最大: [self.最大[0].max(他.最大[0]), self.最大[1].max(他.最大[1]), self.最大[2].max(他.最大[2])],
        }
    }

    /// @explain @contract 2つの箱のうち、あるものを全部囲む箱。両方とも無ければ無い。
    pub(crate) fn calc合わせた箱(一方: Option<Self>, 他方: Option<Self>) -> Option<Self> {
        match (一方, 他方) {
            (Some(一方の箱), Some(他方の箱)) => Some(一方の箱.with箱を合わせた(&他方の箱)),
            (一方の箱, None) => 一方の箱,
            (None, 他方の箱) => 他方の箱,
        }
    }

    /// @contract 最小の角の、東・上・南の成分(メートル)。
    pub(crate) fn 最小(&self) -> [f32; 3] {
        self.最小
    }

    /// @contract 最大の角の、東・上・南の成分(メートル)。
    pub(crate) fn 最大(&self) -> [f32; 3] {
        self.最大
    }
}
