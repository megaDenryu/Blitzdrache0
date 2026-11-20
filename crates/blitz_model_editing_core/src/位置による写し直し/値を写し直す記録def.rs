//! 識別子による対応と、対応しない頂点だけに使う面の補間をまとめる記録。

use std::collections::HashMap;

use blitz_design::{MEntity, M不変Data};

use super::面の値補間def::面の値補間;
use super::{範囲の外の扱い, 記録した値の頂点, 面の上で混ぜる値};
use crate::{位相つきのメッシュ, 記録した面, 頂点の識別子};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 値を写し直す記録<'a, 値> {
    頂点list: Vec<記録した値の頂点<'a, 値>>,
    面list: &'a [記録した面],
}

impl<値: Clone> M不変Data for 値を写し直す記録<'_, 値> {}

impl<'a, 値: 面の上で混ぜる値> 値を写し直す記録<'a, 値> {
    pub(crate) fn from頂点と面(頂点list: Vec<記録した値の頂点<'a, 値>>, 面list: &'a [記録した面]) -> Self {
        Self { 頂点list, 面list }
    }

    pub(crate) fn calc今のメッシュへ写し直した値list(&self, 今のメッシュ: &位相つきのメッシュ, 範囲の外: &範囲の外の扱い<値>) -> Vec<値> {
        let 値map: HashMap<&頂点の識別子, &値> = self.頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.値())).collect();
        let mut 面の補間 = None;
        let mut 値list = Vec::with_capacity(今のメッシュ.頂点list().len());
        for 頂点 in 今のメッシュ.頂点list() {
            let 値 = match 値map.get(頂点.識別子()) {
                Some(値) => (*値).clone(),
                None => {
                    let 面の補間 = 面の補間.get_or_insert_with(|| 面の値補間::from頂点と面(&self.頂点list, self.面list, 今のメッシュ.頂点list()));
                    面の補間.calc値(頂点.位置(), 範囲の外)
                }
            };
            値list.push(値);
        }
        値list
    }
}
