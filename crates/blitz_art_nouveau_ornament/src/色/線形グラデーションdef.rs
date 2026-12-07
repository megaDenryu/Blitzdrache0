//! 線形グラデーション。

use blitz_design::{MValueObject, M不変Data};

use super::{色, 色の止まりList};
use crate::幾何::点;

/// 線形グラデーションとは、始点から終点へ向かって、色の止まりの色を順に混ぜていく塗りのことである。Canvas の `createLinearGradient(x0, y0, x1, y1)` に当たる。
/// 始点と終点の座標は、この塗りで塗るか線を引く操作がその時点で持つ変換の行列で解釈する。
#[derive(Debug, Clone, PartialEq)]
pub struct 線形グラデーション {
    始点: 点,
    終点: 点,
    止まりlist: 色の止まりList,
}

impl M不変Data for 線形グラデーション {}
impl MValueObject for 線形グラデーション {}

impl 線形グラデーション {
    /// 始点と終点から、色の止まりの無いグラデーションを作る。
    pub fn from始点と終点(始点: 点, 終点: 点) -> Self {
        Self {
            始点,
            終点,
            止まりlist: 色の止まりList::default(),
        }
    }

    /// 色の止まりを1つ足したグラデーション。Canvas の `addColorStop(位置, 色)` に当たる。位置は0〜1である。
    #[must_use]
    pub fn with色の止まり(&self, 位置: f64, 色: 色) -> Self {
        Self {
            始点: self.始点,
            終点: self.終点,
            止まりlist: self.止まりlist.with色の止まり(位置, 色),
        }
    }

    /// 位置0の色が来る点。
    pub fn 始点(&self) -> 点 {
        self.始点
    }

    /// 位置1の色が来る点。
    pub fn 終点(&self) -> 点 {
        self.終点
    }

    /// 位置の昇順に並んだ色の止まり。
    pub fn 色の止まりlist(&self) -> &色の止まりList {
        &self.止まりlist
    }
}
