//! @explain 置き換えを除いたハッシュ値: 識別子の中の置き換えた頂点を、全部その元の頂点に戻した形から計算したハッシュの値。

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use blitz_design::{MValueObject, M不変Data};

use crate::要素の生成操作;

// @explain @contract 置き換えを除いたハッシュ値とは、頂点か面の識別子の中の置き換えた頂点(押し出しの根元・面取りの頂点・面取りの弧の点・面取りの角の網の点)を、どの深さにあっても全部その元の頂点に戻した形から計算したハッシュの値のことである。
// 今の要素が、覚えた要素の中の頂点を置き換えた頂点に替えたものなら、2つの値は等しい。値が等しくても置き換えの関係にあるとは限らないので、このハッシュ値が等しい要素だけを、置き換えの回数を数える相手にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct 置き換えを除いたハッシュ値 {
    値: u64,
}

impl M不変Data for 置き換えを除いたハッシュ値 {}
impl MValueObject for 置き換えを除いたハッシュ値 {}

impl 置き換えを除いたハッシュ値 {
    // @explain 置き換えた頂点でない由来の、生成操作と役と、元の要素ごとの置き換えを除いたハッシュ値の列から作る。役については、元の形の頂点の位置や元の形の面の位置など、役が持つ値までハッシュの計算に含める。
    pub(super) fn from由来の材料<役の型: Hash>(生成操作: 要素の生成操作, 役: &役の型, 元の要素の値list: &[Self]) -> Self {
        let mut ハッシュ計算器 = DefaultHasher::new();
        生成操作.hash(&mut ハッシュ計算器);
        役.hash(&mut ハッシュ計算器);
        元の要素の値list.hash(&mut ハッシュ計算器);
        Self { 値: ハッシュ計算器.finish() }
    }

    // @explain @purpose 辺の両端の頂点の値から作る。両端の順は問わない。置き換えると、両端の識別子の小さい方と大きい方が入れ替わりうるためである。
    pub(super) fn from辺の両端(一方: Self, 他方: Self) -> Self {
        let 両端の値 = if 一方.値 <= 他方.値 { [一方.値, 他方.値] } else { [他方.値, 一方.値] };
        let mut ハッシュ計算器 = DefaultHasher::new();
        "辺".hash(&mut ハッシュ計算器);
        両端の値.hash(&mut ハッシュ計算器);
        Self { 値: ハッシュ計算器.finish() }
    }
}
