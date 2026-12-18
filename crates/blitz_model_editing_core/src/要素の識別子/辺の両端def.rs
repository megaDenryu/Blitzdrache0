//! @explain 辺の両端: 辺を、両端の頂点の識別子で指す。

use std::cmp::Ordering;

use blitz_design::{MValueObject, M不変Data};

use super::比較済みの組def::比較済みの組;
use super::識別子のハッシュ器def::識別子の鍵;
use crate::{辺の両端の生成Error, 頂点の識別子};

/// @explain 辺の両端とは、辺の両端の2つの頂点の識別子を、小さい方から順に置いた組のことである。向きを持たず、一方と他方を入れ替えて作っても同じ値になる。辺は識別子を持たず、この組で決まる。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 辺の両端 {
    小さい方の端: 頂点の識別子,
    大きい方の端: 頂点の識別子,
}

impl M不変Data for 辺の両端 {}
impl MValueObject for 辺の両端 {}
impl 識別子の鍵 for 辺の両端 {} // ハッシュへ書くのは両端の2つの頂点の識別子だけである

impl 辺の両端 {
    /// @explain @contract 両端の2つの頂点の識別子から、辺の両端を作る。2つの識別子が同じなら拒む(辺は異なる2つの頂点を結ぶ)。
    pub fn try_from両端の頂点(一方: 頂点の識別子, 他方: 頂点の識別子) -> Result<Self, 辺の両端の生成Error> {
        if 一方 == 他方 {
            return Err(辺の両端の生成Error::両端が同じ頂点 { 頂点: 一方 });
        }
        let (小さい方の端, 大きい方の端) = if 一方 < 他方 { (一方, 他方) } else { (他方, 一方) };
        Ok(Self { 小さい方の端, 大きい方の端 })
    }

    pub fn 小さい方の端(&self) -> &頂点の識別子 {
        &self.小さい方の端
    }

    pub fn 大きい方の端(&self) -> &頂点の識別子 {
        &self.大きい方の端
    }

    /// @explain 両端の頂点の由来の深さのうち、大きい方を返す。
    pub(super) fn 由来の深さ(&self) -> u32 {
        self.小さい方の端.由来の深さ().max(self.大きい方の端.由来の深さ())
    }

    /// @explain 小さい方の端から順に比べる。自動導出(`derive(Ord)`)と同じ順序になる。
    pub(super) fn 比較(&self, 他: &Self, 済み: &mut 比較済みの組) -> Ordering {
        self.小さい方の端.比較(&他.小さい方の端, 済み).then_with(|| self.大きい方の端.比較(&他.大きい方の端, 済み))
    }
}
