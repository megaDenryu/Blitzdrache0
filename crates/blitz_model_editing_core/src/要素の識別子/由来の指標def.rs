//! @explain 由来の指標: 由来を作るときに1度だけ計算して持つ、ハッシュの値と深さ。

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

use blitz_design::{MValueObject, M不変Data};

use crate::{元の要素, 要素の生成操作};

/// @explain @contract 由来の指標とは、由来を作るときに1度だけ計算して持つ、由来のハッシュの値と由来の深さの組のことである。
/// 元の要素のハッシュの値と深さは、元の識別子が持つ値を読むだけなので、入れ子の識別子を木としてたどり直さない。ハッシュの値は保存せず、ファイルから読み込むときに計算し直す。
/// 由来の深さとは、元の要素をたどる階層の数である。元の要素が無い由来は0であり、あれば元の要素の深さの最大値に1を足した値である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 由来の指標 {
    ハッシュ値: u64,
    深さ: u32,
}

impl M不変Data for 由来の指標 {}
impl MValueObject for 由来の指標 {}

impl 由来の指標 {
    /// @explain @contract 由来の生成操作と、元の要素の列と、役から、ハッシュの値と深さを計算する。ハッシュの値は、中身が等しい由来なら等しい。
    pub(super) fn calc<役の型: Hash>(生成操作: &要素の生成操作, 元の要素list: &[元の要素], 役: &役の型) -> Self {
        let mut ハッシュの状態 = DefaultHasher::new();
        生成操作.hash(&mut ハッシュの状態);
        元の要素list.hash(&mut ハッシュの状態);
        役.hash(&mut ハッシュの状態);
        let 深さ = 元の要素list.iter().map(元の要素::由来の深さ).max().map_or(0, |最大| 最大.saturating_add(1));
        Self {
            ハッシュ値: ハッシュの状態.finish(), 深さ
        }
    }

    pub(super) fn ハッシュ値(&self) -> u64 {
        self.ハッシュ値
    }

    pub(super) fn 深さ(&self) -> u32 {
        self.深さ
    }
}
