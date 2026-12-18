//! @explain 既約分数の区間: 元の形のマス目と面取りの面が、1つの向きの上で占める範囲。

use blitz_design::{MValueObject, M不変Data};

use crate::既約分数;

/// @proof @contract 既約分数の区間とは、始まりが終わりより小さい2つの既約分数が囲む範囲 [始まり, 終わり] のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 既約分数の区間 {
    始まり: 既約分数,
    終わり: 既約分数,
}

impl M不変Data for 既約分数の区間 {}
impl MValueObject for 既約分数の区間 {}

impl 既約分数の区間 {
    // @contract @explain 始まりと終わりから区間を作る。前提: 始まりが終わりより小さい(元の形のマス目は分割した隣り合う目盛りの間であり、常に満たす)。このクレートの中だけで使い、外へは読むメソッドだけを公開する。
    pub(crate) fn from始まりと終わり(始まり: 既約分数, 終わり: 既約分数) -> Self {
        assert!(始まり < 終わり, "既約分数の区間は始まりが終わりより小さくなければならない。元の形のマス目は隣り合う目盛りの間を取るのでこの不変条件が成り立つ");
        Self { 始まり, 終わり }
    }

    pub fn 始まり(&self) -> 既約分数 {
        self.始まり
    }

    pub fn 終わり(&self) -> 既約分数 {
        self.終わり
    }

    // @explain 他の区間の両端が、自分の区間の中(端を含む)にあるか。
    pub(crate) fn 含むか(&self, 他: Self) -> bool {
        self.始まり <= 他.始まり && 他.終わり <= self.終わり
    }
}
