//! @explain @contract 写し直しの元の面: 控えた面1つを扇形に分けた三角形が、UVの三角形Listのどこにあるかと、その面の法線。面の角の値補間が、一番近い元の面を決めた後に、その面の上だけで値を混ぜるために持つ。
//! 三角形そのものは、三角形の列に1つだけ持つ。この値は、列へ三角形を足したときに返された通し番号の範囲でそれらを指す。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 方向};

use super::値を持つ三角形list::UVの三角形List;
use crate::位相つきのメッシュの形::try_calc角の位置listの法線;
use crate::面の角のUV;

// @explain @contract 写し直しの元の面とは、控えた面1つを最初の角から扇形に分けた三角形のうち面積が零でないものの、三角形の列の中の通し番号の範囲と、面の全部の角から計算した法線(面積が零なら無い)の組のことである。
// 三角形の角の値は、元の面の面の角の値であり、別の面の値を混ぜない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 写し直しの元の面 {
    三角形の範囲: Range<usize>,
    法線: Option<方向<ローカル>>,
}

impl M不変Data for 写し直しの元の面 {}
impl MValueObject for 写し直しの元の面 {}

impl 写し直しの元の面 {
    // @explain 面の角の位置と、その面を扇形に分けて三角形の列へ足したときに返った通し番号の範囲から作る。
    pub(super) fn from三角形の範囲と角の位置list(三角形の範囲: Range<usize>, 角の位置list: &[位置<ローカル>]) -> Self {
        Self {
            三角形の範囲,
            法線: try_calc角の位置listの法線(角の位置list).ok(),
        }
    }

    // @explain 面積が零でない三角形の数。
    pub(super) fn 三角形の数(&self) -> usize {
        self.三角形の範囲.len()
    }

    // @explain 今の面の法線とこの面の法線の内積が負(表と裏が逆)か。どちらかの法線が無い(面積が零)ときは、向きを比べられないので逆でないとする。
    pub(super) fn 表と裏が逆か(&self, 今の面の法線: Option<方向<ローカル>>) -> bool {
        match (self.法線, 今の面の法線) {
            (Some(元の法線), Some(今の法線)) => 元の法線.内積(&今の法線) < 0.0,
            (None, _) | (_, None) => false,
        }
    }

    // @explain 対象の位置に一番近い、この面の三角形の上の点の重心座標で、三角形の角の UV を混ぜた UV。三角形の外にある位置はその三角形上の最近点へ寄せる。同じ距離なら通し番号の小さい三角形を採る。三角形が無ければ None を返す。三角形の列は、この面の三角形を足した列である。
    pub(super) fn calc位置のuv(&self, 三角形list: &UVの三角形List, 対象: 位置<ローカル>) -> Option<面の角のUV> {
        三角形list.find通し番号の範囲の最近点のuv(self.三角形の範囲.clone(), 対象)
    }
}
