//! 線形グラデーション。

use blitz_design::{MValueObject, M不変Data};

use super::{色, 配色点List};
use crate::幾何::点;

/// 線形グラデーションとは、始点から終点へ向かって、配色点の色を順に混ぜていく塗りのことである。Canvas の `createLinearGradient(x0, y0, x1, y1)` に当たる。
/// 始点と終点の座標は、この塗りで塗るか線を引く操作がその時点で持つ変換の行列で解釈する。
#[derive(Debug, Clone, PartialEq)]
pub struct 線形グラデーション {
    始点: 点,
    終点: 点,
    配色点list: 配色点List,
}

impl M不変Data for 線形グラデーション {}
impl MValueObject for 線形グラデーション {}

impl 線形グラデーション {
    /// 始点と終点から、配色点の無いグラデーションを作る。
    pub fn from始点と終点(始点: 点, 終点: 点) -> Self {
        Self {
            始点,
            終点,
            配色点list: 配色点List::default(),
        }
    }

    /// 配色点を1つ足したグラデーション。Canvas の `addColorStop(位置, 色)` に当たる。位置は0〜1である。
    #[must_use]
    pub fn with配色点(&self, 位置: f64, 色: 色) -> Self {
        Self {
            始点: self.始点,
            終点: self.終点,
            配色点list: self.配色点list.with配色点(位置, 色),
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

    /// 位置の昇順に並んだ配色点。
    pub fn 配色点list(&self) -> &配色点List {
        &self.配色点list
    }
}
