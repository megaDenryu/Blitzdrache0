//! @explain @coupled @purpose 範囲の格子点の位置: チャンクの格子点の範囲の格子点を、範囲の中の番号(南の行を外側、東の列を内側に数える)の順に、チャンクの北西の角から測った水平の位置で並べる計算。
//! 切土盛土と泥の焼き直しが、範囲の全部の格子点(縁を含む)を同じ順に走査するために使う。順は `格子点の矩形::範囲の矩形` の走査と同じであり、切り出した値listと番号が揃う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

use crate::{チャンクの北西の角から測った水平の位置, チャンクの格子点の範囲};

/// @explain 範囲の格子点の位置とは、範囲の1辺の格子点の数と、隣り合う格子点の間隔の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 範囲の格子点の位置 {
    一辺の格子点の数: u32,
    格子間隔: f64,
}

impl M不変Data for 範囲の格子点の位置 {}
impl MValueObject for 範囲の格子点の位置 {}

impl 範囲の格子点の位置 {
    pub(crate) fn from範囲(範囲: &チャンクの格子点の範囲) -> Self {
        Self {
            一辺の格子点の数: u32::from(範囲.区画割り().チャンクあたりの格子解像度().升目の数()) + 1,
            格子間隔: 範囲.区画割り().倍精度の格子間隔(),
        }
    }

    // @explain 範囲の格子点の数。
    pub(crate) fn 格子点の数(&self) -> usize {
        usize::try_from(self.一辺の格子点の数 * self.一辺の格子点の数).unwrap_or_else(|_| panic!("範囲の格子点の数が usize に収まるという不変条件が破られた"))
    }

    // @explain 範囲の中の番号の格子点の、チャンクの北西の角から測った水平の位置。
    pub(crate) fn 番号の位置(&self, 範囲の中の番号: u32) -> チャンクの北西の角から測った水平の位置 {
        let 東の列 = 範囲の中の番号 % self.一辺の格子点の数;
        let 南の行 = 範囲の中の番号 / self.一辺の格子点の数;
        チャンクの北西の角から測った水平の位置::from東と南へ測った長さ(大域メートル::new(f64::from(東の列) * self.格子間隔), 大域メートル::new(f64::from(南の行) * self.格子間隔))
    }

    // @explain 範囲の中の番号を、0から格子点の数まで順に並べる。
    pub(crate) fn iter番号(&self) -> impl Iterator<Item = u32> {
        0..self.一辺の格子点の数 * self.一辺の格子点の数
    }
}
