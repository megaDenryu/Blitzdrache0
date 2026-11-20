//! 距離と三角形の通し番号で比較し、採用した最近点の値を計算する候補。

use blitz_design::M不変Data;

use super::三角形の通し番号def::三角形の通し番号;
use super::写し直しの距離def::写し直しの距離;
use super::最近点の重心座標def::最近点の重心座標;
use super::面の上で混ぜる値;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 最近点の候補<'a, 値> {
    通し番号: 三角形の通し番号,
    最近点: 最近点の重心座標,
    角の値list: [&'a 値; 3],
}

impl<値: Clone> M不変Data for 最近点の候補<'_, 値> {}

impl<'a, 値: 面の上で混ぜる値> 最近点の候補<'a, 値> {
    pub(super) fn from通し番号と最近点と値(通し番号: 三角形の通し番号, 最近点: 最近点の重心座標, 角の値list: [&'a 値; 3]) -> Self {
        Self { 通し番号, 最近点, 角の値list }
    }

    pub(super) fn 距離(&self) -> 写し直しの距離 {
        self.最近点.距離()
    }

    pub(super) fn より優先するか(&self, 他: &Self) -> bool {
        self.距離() < 他.距離() || (self.距離() == 他.距離() && self.通し番号 < 他.通し番号)
    }

    pub(super) fn calc値(&self) -> 値 {
        値::calc重心座標で混ぜた(self.角の値list, self.最近点.重みlist())
    }
}
