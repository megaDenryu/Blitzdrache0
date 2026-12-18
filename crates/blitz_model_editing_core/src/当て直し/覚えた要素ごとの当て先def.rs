//! @explain 覚えた要素ごとの当て先: 覚えた要素の1つずつが見つけた当て先と、そこから決まる当て直しの状態。

use std::collections::BTreeSet;

use crate::層の状態;

/// @explain @contract 覚えた要素ごとの当て先とは、「選ぶ」で覚えた要素の1つずつについて、当て直しが見つけた今のメッシュの要素の番号の集まりを、覚えた要素の数だけ並べたもののことである。
/// 覚えた1つの要素が、細かくなった複数の要素や、覚えた要素の複数の置き換えへ当たることがあるので、覚えた数と当てた要素の数は比べられない。当て直せたかは、覚えた要素ごとに、当て先が1つ以上あったかで決める。
pub(super) struct 覚えた要素ごとの当て先<番号> {
    当て先list: Vec<BTreeSet<番号>>, // 覚えた要素1つにつき1つの、当て先の番号の集まり。見つからなければ空
}

impl<番号: Ord + Copy> 覚えた要素ごとの当て先<番号> {
    // @explain 覚えた要素ごとの当て先の列から作る。
    pub(super) fn from当て先list(当て先list: Vec<BTreeSet<番号>>) -> Self {
        Self { 当て先list }
    }

    // @explain 覚えた要素の全部に当て先があれば当てた。1つも無ければ当て先の全部を失った。それ以外は当て先の一部を失った。覚えた要素が空なら当てた。
    pub(super) fn calc状態(&self) -> 層の状態 {
        let 当て先のある要素の数 = self.当て先list.iter().filter(|当て先| !当て先.is_empty()).count();
        if 当て先のある要素の数 == self.当て先list.len() {
            層の状態::当てた
        } else if 当て先のある要素の数 == 0 {
            層の状態::当て先の全部を失った
        } else {
            層の状態::当て先の一部を失った
        }
    }

    // @explain 覚えた要素の当て先の全部を、1つの集まりにまとめた番号の集合。
    pub(super) fn to当てた番号set(&self) -> BTreeSet<番号> {
        self.当て先list.iter().flatten().copied().collect()
    }
}
