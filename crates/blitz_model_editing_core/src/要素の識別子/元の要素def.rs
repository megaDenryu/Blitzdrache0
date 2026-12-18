//! @explain 元の要素: 由来の中の、要素を作る材料になった下の層の要素。

use std::cmp::Ordering;

use blitz_design::{MValueObject, M不変Data};

use super::比較済みの組def::比較済みの組;
use crate::{辺の両端, 面の識別子, 頂点の識別子};

/// @explain @purpose 元の要素とは、ある要素を作る材料になった下の層の要素のことである。頂点・辺・面のどれかである。
/// 押し出しの側面は辺から、ふたは面から作るので、3つを選択肢に持つ。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 元の要素 {
    頂点(頂点の識別子),
    辺(辺の両端),
    面(面の識別子),
}

impl M不変Data for 元の要素 {}
impl MValueObject for 元の要素 {}

impl 元の要素 {
    /// @explain 元の要素の由来の深さ。辺は、両端の頂点の由来の深さの大きい方である。
    pub(super) fn 由来の深さ(&self) -> u32 {
        match self {
            元の要素::頂点(頂点) => 頂点.由来の深さ(),
            元の要素::辺(辺) => 辺.由来の深さ(),
            元の要素::面(面) => 面.由来の深さ(),
        }
    }

    /// @explain 選択肢の宣言順(頂点・辺・面)で先に大小を決め、同じ選択肢どうしは中身を比べる。自動導出(`derive(Ord)`)と同じ順序になる。
    pub(super) fn 比較(&self, 他: &Self, 済み: &mut 比較済みの組) -> Ordering {
        match (self, 他) {
            (元の要素::頂点(一方), 元の要素::頂点(他方)) => 一方.比較(他方, 済み),
            (元の要素::頂点(_), 元の要素::辺(_) | 元の要素::面(_)) => Ordering::Less,
            (元の要素::辺(一方), 元の要素::辺(他方)) => 一方.比較(他方, 済み),
            (元の要素::辺(_), 元の要素::頂点(_)) => Ordering::Greater,
            (元の要素::辺(_), 元の要素::面(_)) => Ordering::Less,
            (元の要素::面(一方), 元の要素::面(他方)) => 一方.比較(他方, 済み),
            (元の要素::面(_), 元の要素::頂点(_) | 元の要素::辺(_)) => Ordering::Greater,
        }
    }

    /// @explain 元の要素の列を、先頭から順に比べる。最初に違った所で決まり、全部同じなら短い方が小さい。
    pub(super) fn listを比較(一方: &[Self], 他方: &[Self], 済み: &mut 比較済みの組) -> Ordering {
        for (一方の要素, 他方の要素) in 一方.iter().zip(他方) {
            let 結果 = 一方の要素.比較(他方の要素, 済み);
            if 結果 != Ordering::Equal {
                return 結果;
            }
        }
        一方.len().cmp(&他方.len())
    }
}
