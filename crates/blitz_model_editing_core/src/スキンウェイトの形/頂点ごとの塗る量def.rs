//! @explain @contract 頂点ごとの塗る量: ブラシが1回で塗る、頂点の識別子とスキンの重みの組の列。同じ頂点は1回だけ現れる。

use std::collections::HashSet;

use blitz_design::{MValueObject, M不変Data};

use super::{スキンの重み, 頂点ごとの塗る量の生成Error};
use crate::頂点の識別子;

/// @explain @contract @coupled 頂点ごとの塗る量とは、ブラシが1回で塗る、頂点の識別子と、その頂点に塗る量(スキンの重み)の組の列のことである。同じ頂点は1回だけ現れる。
/// 持つのは、スキンの層の結果のメッシュにある頂点だけである。スキンの層より上の層だけにある頂点は、ブラシの量を作る側(画面)が外す。結果に無い頂点は、コマンドの確認で断る。
#[derive(Debug, Clone, PartialEq)]
pub struct 頂点ごとの塗る量 {
    組list: Vec<(頂点の識別子, スキンの重み)>,
}

impl M不変Data for 頂点ごとの塗る量 {}
impl MValueObject for 頂点ごとの塗る量 {}

impl 頂点ごとの塗る量 {
    /// @explain 頂点と量の組の列を確認して、頂点ごとの塗る量を作る。同じ頂点が2回現れれば断る。
    pub fn try_from組list(組list: Vec<(頂点の識別子, スキンの重み)>) -> Result<Self, 頂点ごとの塗る量の生成Error> {
        let mut 現れた頂点set: HashSet<&頂点の識別子> = HashSet::with_capacity(組list.len());
        for (頂点, _) in &組list {
            if !現れた頂点set.insert(頂点) {
                return Err(頂点ごとの塗る量の生成Error::頂点が重なっている { 頂点: 頂点.clone() });
            }
        }
        Ok(Self { 組list })
    }

    /// @explain 頂点と塗る量の組の列。渡した順である。
    pub fn 組list(&self) -> &[(頂点の識別子, スキンの重み)] {
        &self.組list
    }
}
