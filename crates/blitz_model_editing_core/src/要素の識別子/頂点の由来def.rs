//! @proof 頂点の由来: 頂点の識別子の中身。生成操作・元の要素の列・役の組。

use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
};

use blitz_design::M共有される不変Data;

use super::{比較済みの組def::比較済みの組, 由来の指標def::由来の指標};
use crate::{元の要素, 要素の生成操作, 頂点の役};

/// @proof @purpose @explain 頂点の由来とは、頂点の生成操作と、元の要素の列と、役の組のことである。
/// 入れ子の識別子が複製を重ねないように、頂点の識別子が `Arc` で共有して持つので、`M共有される不変Data` を名乗る。
/// ハッシュの値と由来の深さは、作るときに1度だけ計算して持つ。ハッシュの計算では持った値を書き出すだけである。等価判定ではハッシュ値が違えば先に不一致と判定し、等価判定と順序の比較は、共有した由来を木として展開せずに行う。
#[derive(Debug)]
pub struct 頂点の由来 {
    生成操作: 要素の生成操作,
    元の要素list: Vec<元の要素>,
    役: 頂点の役,
    指標: 由来の指標,
}

impl M共有される不変Data for 頂点の由来 {}

impl PartialEq for 頂点の由来 {
    fn eq(&self, 他: &Self) -> bool {
        self.指標.ハッシュ値() == 他.指標.ハッシュ値() && self.cmp(他) == Ordering::Equal
    }
}

impl Eq for 頂点の由来 {}

impl PartialOrd for 頂点の由来 {
    fn partial_cmp(&self, 他: &Self) -> Option<Ordering> {
        Some(self.cmp(他))
    }
}

impl Ord for 頂点の由来 {
    fn cmp(&self, 他: &Self) -> Ordering {
        self.比較(他, &mut 比較済みの組::default())
    }
}

impl Hash for 頂点の由来 {
    fn hash<H: Hasher>(&self, 状態: &mut H) {
        状態.write_u64(self.指標.ハッシュ値());
    }
}

impl 頂点の由来 {
    /// @explain @contract 生成操作と、元の要素の列と、役から、頂点の由来を作る。元の形の層が作る頂点では、元の要素の列は空である。
    pub fn from生成操作と元の要素と役(生成操作: 要素の生成操作, 元の要素list: Vec<元の要素>, 役: 頂点の役) -> Self {
        let 指標 = 由来の指標::calc(&生成操作, &元の要素list, &役);
        Self { 生成操作, 元の要素list, 役, 指標 }
    }

    pub fn 生成操作(&self) -> 要素の生成操作 {
        self.生成操作
    }

    pub fn 元の要素list(&self) -> &[元の要素] {
        &self.元の要素list
    }

    pub fn 役(&self) -> &頂点の役 {
        &self.役
    }

    /// @proof 由来の深さ。元の要素が無ければ0であり、あれば元の要素の深さの最大値に1を足した値である。
    pub(super) fn 深さ(&self) -> u32 {
        self.指標.深さ()
    }

    /// @explain 生成操作・元の要素の列・役の順に比べる。元の要素の列は、比較済みの組を通して比べ、すでに比べ始めた組は等しいものとして飛ばす。
    pub(super) fn 比較(&self, 他: &Self, 済み: &mut 比較済みの組) -> Ordering {
        self.生成操作
            .cmp(&他.生成操作)
            .then_with(|| 済み.元の要素listを比べる(self, &self.元の要素list, 他, &他.元の要素list))
            .then_with(|| self.役.cmp(&他.役))
    }
}
