//! 放射グラデーション。

use blitz_design::{MValueObject, M不変Data};

use super::{色, 配色点List};
use crate::幾何::円;

/// 放射グラデーションとは、始めの円から終わりの円へ広がる円の列に沿って、配色点の色を順に混ぜていく塗りのことである。Canvas の `createRadialGradient(x0, y0, r0, x1, y1, r1)` に当たる。
/// 2つの円の座標と半径は、この塗りで塗るか線を引く操作がその時点で持つ変換の行列で解釈する。
#[derive(Debug, Clone, PartialEq)]
pub struct 放射グラデーション {
    始めの円: 円,
    終わりの円: 円,
    配色点list: 配色点List,
}

impl M不変Data for 放射グラデーション {}
impl MValueObject for 放射グラデーション {}

impl 放射グラデーション {
    /// 始めの円(位置0)と終わりの円(位置1)から、配色点の無いグラデーションを作る。
    pub fn from始めの円と終わりの円(始めの円: 円, 終わりの円: 円) -> Self {
        Self {
            始めの円,
            終わりの円,
            配色点list: 配色点List::default(),
        }
    }

    /// 配色点を1つ足したグラデーション。Canvas の `addColorStop(位置, 色)` に当たる。位置は0〜1である。
    #[must_use]
    pub fn with配色点(&self, 位置: f64, 色: 色) -> Self {
        Self {
            始めの円: self.始めの円,
            終わりの円: self.終わりの円,
            配色点list: self.配色点list.with配色点(位置, 色),
        }
    }

    /// 位置0の色が来る円。
    pub fn 始めの円(&self) -> 円 {
        self.始めの円
    }

    /// 位置1の色が来る円。
    pub fn 終わりの円(&self) -> 円 {
        self.終わりの円
    }

    /// 位置の昇順に並んだ配色点。
    pub fn 配色点list(&self) -> &配色点List {
        &self.配色点list
    }
}
