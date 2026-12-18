//! @explain @purpose UVの三角形: 控えた形の元の面を扇形に分けた三角形1つの角の位置と、角の UV と、並び順を持つ値。`UVの三角形List` の要素である。
//! 値を持つ三角形(面の値補間が使う)と違い、角の値への参照ではなく値そのものを持つ。`面の角のUV` は `Copy` の小さな値なので、写し直しの索引をドラッグのあいだ借用無しで持てるようにするためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

use super::super::写し直しの三角形def::写し直しの三角形;
use super::super::座標軸に沿った箱def::座標軸に沿った箱;
use super::super::最近点の距離と重心座標def::最近点の距離と重心座標;
use super::super::面の上で混ぜる値;
use super::三角形の並び順;
use crate::面の角のUV;

/// @explain UVの三角形とは、控えた形の元の面を扇形に分けた三角形1つの、角の位置と面内の方向(写し直しの三角形)と、3つの角の UV と、三角形の並び順と、三角形を囲む箱の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct UVの三角形 {
    並び順: 三角形の並び順,
    三角形: 写し直しの三角形,
    角のuvlist: [面の角のUV; 3],
    範囲: 座標軸に沿った箱,
}

impl M不変Data for UVの三角形 {}
impl MValueObject for UVの三角形 {}

impl UVの三角形 {
    // @contract 面積がほぼ零の三角形は作らない(`写し直しの三角形::from角list`)。
    pub(super) fn from並び順と角(並び順: 三角形の並び順, 角list: [位置<ローカル>; 3], 角のuvlist: [面の角のUV; 3]) -> Option<Self> {
        let 三角形 = 写し直しの三角形::from角list(角list)?;
        let [最初の角, 角1, 角2] = *三角形.角list();
        let 範囲 = 座標軸に沿った箱::from最初の位置と残り(最初の角, [角1, 角2]);
        Some(Self { 並び順, 三角形, 角のuvlist, 範囲 })
    }

    pub(super) fn 並び順(&self) -> 三角形の並び順 {
        self.並び順
    }

    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        self.範囲
    }

    // @explain 対象の位置に一番近い、この三角形の上の点までの距離の2乗と、その点の重心座標。三角形の外にある位置は三角形の上の最近点へ寄せる。
    pub(super) fn calc最近点(&self, 対象: 位置<ローカル>) -> 最近点の距離と重心座標 {
        self.三角形.calc最近点の距離と重心座標(対象)
    }

    // @explain 最近点の重心座標で、3つの角の UV を混ぜた UV。
    pub(super) fn calc最近点のuv(&self, 最近点: &最近点の距離と重心座標) -> 面の角のUV {
        面の角のUV::calc重心座標で混ぜた値(self.角のuvlist.each_ref(), 最近点.重心座標())
    }
}
