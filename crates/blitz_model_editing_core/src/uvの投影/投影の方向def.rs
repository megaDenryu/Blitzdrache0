//! @explain 投影の方向: 箱の6方向への投影で、面を写す座標軸の向き(+X・−X・+Y・−Y・+Z・−Z)。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 方向};

use super::投影した点;

// @explain 投影の方向とは、箱の6方向への投影で、面を写す平面を決める座標軸の向きのことである。面の表の向きの成分の絶対値が最大の軸と、その符号で選ぶ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum 投影の方向 {
    正のX,
    負のX,
    正のY,
    負のY,
    正のZ,
    負のZ,
}

impl M不変Data for 投影の方向 {}
impl MValueObject for 投影の方向 {}

impl 投影の方向 {
    // @explain @contract 面の表の向きから方向を選ぶ。成分の絶対値が最大の軸を選び、絶対値が等しい軸があるときは x・y・z の順で前の軸を選ぶ。単位ベクトル(長さ1)なので、選んだ成分は0でない。
    pub(super) fn from面の向き(向き: &方向<ローカル>) -> Self {
        let (x, y, z) = (向き.x(), 向き.y(), 向き.z());
        if x.abs() >= y.abs() && x.abs() >= z.abs() {
            if x > 0.0 { Self::正のX } else { Self::負のX }
        } else if y.abs() >= z.abs() {
            if y > 0.0 { Self::正のY } else { Self::負のY }
        } else if z > 0.0 {
            Self::正のZ
        } else {
            Self::負のZ
        }
    }

    // @explain 3次元の位置を、この方向の投影の平面の点へ写す。外から見て鏡に映らない向きにする。+X が (−z, y)、−X が (z, y)、+Y が (x, −z)、−Y が (x, z)、+Z が (x, y)、−Z が (−x, y) である。
    pub(super) fn calc投影した点(self, 点: 位置<ローカル>) -> 投影した点 {
        let (x, y, z) = (f64::from(点.x().値()), f64::from(点.y().値()), f64::from(点.z().値()));
        let (u, v) = match self {
            Self::正のX => (-z, y),
            Self::負のX => (z, y),
            Self::正のY => (x, -z),
            Self::負のY => (x, z),
            Self::正のZ => (x, y),
            Self::負のZ => (-x, y),
        };
        投影した点::from成分(u, v)
    }
}
