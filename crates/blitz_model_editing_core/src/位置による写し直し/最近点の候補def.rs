//! 距離と三角形の通し番号で比較し、採用した最近点の値を計算する候補。

use super::値を持つ三角形listdef::三角形の通し番号;
use super::最近点の距離と重心座標def::最近点の距離と重心座標;
use super::距離の2乗def::距離の2乗;
use super::面の上で混ぜる値;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 最近点の候補<'a, 値> {
    通し番号: 三角形の通し番号,
    最近点: 最近点の距離と重心座標,
    角の値list: [&'a 値; 3],
}

impl<'a, 値: 面の上で混ぜる値> 最近点の候補<'a, 値> {
    pub(super) fn from通し番号と最近点と値(通し番号: 三角形の通し番号, 最近点: 最近点の距離と重心座標, 角の値list: [&'a 値; 3]) -> Self {
        Self { 通し番号, 最近点, 角の値list }
    }

    pub(super) fn 距離の2乗(&self) -> 距離の2乗 {
        self.最近点.距離の2乗()
    }

    // 最近点を持つ三角形の通し番号。最近点の三角形がどの元の面に属するかを参照するときに使う。
    pub(super) fn 通し番号(&self) -> 三角形の通し番号 {
        self.通し番号
    }

    pub(super) fn 他より優先するか(&self, 他: &Self) -> bool {
        self.距離の2乗() < 他.距離の2乗() || (self.距離の2乗() == 他.距離の2乗() && self.通し番号 < 他.通し番号)
    }

    pub(super) fn calc値(&self) -> 値::写し直した値 {
        値::calc重心座標で混ぜた値(self.角の値list, self.最近点.重心座標())
    }
}
