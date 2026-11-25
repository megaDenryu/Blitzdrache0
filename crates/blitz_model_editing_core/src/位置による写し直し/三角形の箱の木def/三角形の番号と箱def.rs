//! 三角形の番号と箱: 木を作るあいだだけ使う、三角形の通し番号と、その三角形を囲む箱の組。
//! 木を分けるたびに三角形の列から箱を飛び飛びに読まず、この組の連続した列を読んで並べ替えるために持つ。三角形1つの値(約150バイト)でなく、番号と箱(約32バイト)だけを並べ替える。

use blitz_design::{MValueObject, M不変Data};

use super::super::値を持つ三角形listdef::三角形の通し番号;
use super::super::座標軸に沿った箱def::座標軸に沿った箱;

/// 三角形の番号と箱とは、三角形の通し番号と、その三角形を囲む箱の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 三角形の番号と箱 {
    通し番号: 三角形の通し番号,
    箱: 座標軸に沿った箱,
}

impl M不変Data for 三角形の番号と箱 {}
impl MValueObject for 三角形の番号と箱 {}

impl 三角形の番号と箱 {
    pub(super) fn from通し番号と箱(通し番号: 三角形の通し番号, 箱: 座標軸に沿った箱) -> Self {
        Self { 通し番号, 箱 }
    }

    pub(super) fn 通し番号(&self) -> 三角形の通し番号 {
        self.通し番号
    }

    pub(super) fn 箱(&self) -> 座標軸に沿った箱 {
        self.箱
    }
}
