//! 放射グラデーション。

use blitz_design::{MValueObject, M不変Data};

use super::{色, 色の止まりList};
use crate::幾何::円;

/// 放射グラデーションとは、始めの円から終わりの円へ広がる円の列に沿って、色の止まりの色を順に混ぜていく塗りのことである。Canvas の `createRadialGradient(x0, y0, r0, x1, y1, r1)` に当たる。
/// 2つの円の座標と半径は、この塗りで塗るか線を引く操作がその時点で持つ変換の行列で解釈する。
#[derive(Debug, Clone, PartialEq)]
pub struct 放射グラデーション {
    始めの円: 円,
    終わりの円: 円,
    止まりlist: 色の止まりList,
}

impl M不変Data for 放射グラデーション {}
impl MValueObject for 放射グラデーション {}

impl 放射グラデーション {
    /// 始めの円(位置0)と終わりの円(位置1)から、色の止まりの無いグラデーションを作る。
    pub fn from始めの円と終わりの円(始めの円: 円, 終わりの円: 円) -> Self {
        Self {
            始めの円,
            終わりの円,
            止まりlist: 色の止まりList::default(),
        }
    }

    /// 色の止まりを1つ足したグラデーション。Canvas の `addColorStop(位置, 色)` に当たる。位置は0〜1である。
    #[must_use]
    pub fn with色の止まり(&self, 位置: f64, 色: 色) -> Self {
        Self {
            始めの円: self.始めの円,
            終わりの円: self.終わりの円,
            止まりlist: self.止まりlist.with色の止まり(位置, 色),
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

    /// 位置の昇順に並んだ色の止まり。
    pub fn 色の止まりlist(&self) -> &色の止まりList {
        &self.止まりlist
    }
}
