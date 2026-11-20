//! 三角形の幾何と角の値を結び、索引が使う箱と元の並び順を保持する値。

use blitz_design::M不変Data;
use blitz_math::{ローカル, 位置};

use super::三角形の通し番号def::三角形の通し番号;
use super::写し直しの三角形def::写し直しの三角形;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 値を持つ三角形<'a, 値> {
    三角形: 写し直しの三角形,
    角の値list: [&'a 値; 3],
    通し番号: 三角形の通し番号,
    範囲: 座標軸に沿った箱,
}

impl<値: Clone> M不変Data for 値を持つ三角形<'_, 値> {}

impl<'a, 値: 面の上で混ぜる値> 値を持つ三角形<'a, 値> {
    pub(super) fn from角と値と通し番号(角list: [位置<ローカル>; 3], 角の値list: [&'a 値; 3], 通し番号: 三角形の通し番号) -> Option<Self> {
        let 三角形 = 写し直しの三角形::from角list(角list)?;
        let 範囲 = match 座標軸に沿った箱::from位置list(三角形.角list().iter().copied()) {
            Some(範囲) => 範囲,
            None => panic!("補間する三角形には3つの角がある不変条件が破れている"),
        };
        Some(Self {
            三角形, 角の値list, 通し番号, 範囲
        })
    }

    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        self.範囲
    }

    pub(super) fn calc最近点(&self, 対象: 位置<ローカル>) -> 最近点の候補<'a, 値> {
        最近点の候補::from通し番号と最近点と値(self.通し番号, self.三角形.calc最近点の距離と重心座標(対象), self.角の値list)
    }
}
