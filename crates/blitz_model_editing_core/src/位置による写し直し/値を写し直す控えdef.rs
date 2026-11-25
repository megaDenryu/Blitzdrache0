//! 識別子で追える頂点の値の引き継ぎと、追えない頂点だけに使う面の補間をまとめる控え。

use std::cell::LazyCell;
use std::collections::HashMap;

use blitz_design::MEntity;

use super::面の値補間def::面の値補間;
use super::{控えた値の頂点, 範囲の外の扱い, 面の上で混ぜる値};
use crate::要素の識別子::識別子のハッシュ器;
use crate::{位相つきのメッシュ, 控えた面, 頂点の識別子};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 値を写し直す控え<'a, 値> {
    頂点list: Vec<控えた値の頂点<'a, 値>>,
    面list: &'a [控えた面],
}

impl<'a, 値: 面の上で混ぜる値> 値を写し直す控え<'a, 値> {
    pub(crate) fn from頂点と面(頂点list: Vec<控えた値の頂点<'a, 値>>, 面list: &'a [控えた面]) -> Self {
        Self { 頂点list, 面list }
    }

    // 識別子で追えた頂点は控えの値を使い、追えない頂点だけを面の補間で写し直す。面の補間は、追えない頂点が初めて出たときに作る。
    pub(crate) fn calc今のメッシュへ写し直した値list(&self, 今のメッシュ: &位相つきのメッシュ, 範囲の外: &範囲の外の扱い<値::写し直した値>) -> Vec<値::写し直した値> {
        let 値map = self.calc識別子ごとの値map();
        let 面の補間 = LazyCell::new(|| 面の値補間::from頂点と面(&self.頂点list, self.面list, 今のメッシュ.頂点list(), 範囲の外));
        今のメッシュ
            .頂点list()
            .iter()
            .map(|頂点| match 値map.get(頂点.識別子()) {
                Some(値) => (*値).clone().into(),
                None => 面の補間.calc値(頂点.位置(), 範囲の外),
            })
            .collect()
    }

    // 控えた頂点の識別子と、その頂点の値の対応表。
    fn calc識別子ごとの値map(&self) -> HashMap<&頂点の識別子, &値, 識別子のハッシュ器> {
        self.頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.値())).collect()
    }
}
