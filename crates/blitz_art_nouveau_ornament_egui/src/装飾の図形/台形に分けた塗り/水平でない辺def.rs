//! @explain 水平でない辺。

use blitz_art_nouveau_ornament::幾何::{ずれ, 点};
use blitz_design::{MValueObject, M不変Data};

// @explain 水平でない辺とは、塗る領域の輪郭の辺のうち水平でないものを、上の端(y が小さいほう)と下の端で持ったもののことである。
// 巻き数への寄与は、輪郭が下へ向かう辺で+1、上へ向かう辺で-1である。高さの区間の中の点の巻き数は、その点より左にある辺の寄与の和である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 水平でない辺 {
    上の端: 点,
    下の端: 点,
    巻き数への寄与: i32,
}

impl M不変Data for 水平でない辺 {}
impl MValueObject for 水平でない辺 {}

impl 水平でない辺 {
    // @explain 輪郭の辺の始めと終わりから作る。水平な辺は高さの区間の中の巻き数を変えないので、作らずに None を返す。
    pub(super) fn from輪郭の辺(始め: 点, 終わり: 点) -> Option<Self> {
        if 始め.y() < 終わり.y() {
            Some(Self {
                上の端: 始め,
                下の端: 終わり,
                巻き数への寄与: 1,
            })
        } else if 始め.y() > 終わり.y() {
            Some(Self {
                上の端: 終わり,
                下の端: 始め,
                巻き数への寄与: -1,
            })
        } else {
            None
        }
    }

    pub(super) const fn 上の端(&self) -> 点 {
        self.上の端
    }

    pub(super) const fn 下の端(&self) -> 点 {
        self.下の端
    }

    pub(super) const fn 巻き数への寄与(&self) -> i32 {
        self.巻き数への寄与
    }

    // @explain 高さでの辺の x。端の高さでは端の x をそのまま返し、隣の高さの区間と丸めの差で食い違わないようにする。
    pub(super) fn calc横の位置(&self, 高さ: f64) -> f64 {
        if 高さ <= self.上の端.y() {
            return self.上の端.x();
        }
        if 高さ >= self.下の端.y() {
            return self.下の端.x();
        }
        let 割合 = (高さ - self.上の端.y()) / (self.下の端.y() - self.上の端.y());
        self.上の端.x() + (self.下の端.x() - self.上の端.x()) * 割合
    }

    // @explain 辺の上の端と下の端のうち、左にあるほうの x。
    pub(super) fn calc最も左の横の位置(&self) -> f64 {
        self.上の端.x().min(self.下の端.x())
    }

    // @explain 辺の上の端と下の端のうち、右にあるほうの x。
    pub(super) fn calc最も右の横の位置(&self) -> f64 {
        self.上の端.x().max(self.下の端.x())
    }

    // @explain @contract 辺に垂直で左(x の負の側)を向く、長さ1のずれ。下の端の y が上の端より大きいので、x の成分はいつも負である。
    pub(super) fn calc左を向く法線(&self) -> ずれ {
        let 向き = self.下の端 - self.上の端;
        let 長さ = 向き.calc長さ();
        向き.calc直角に回したずれ() / 長さ
    }
}
