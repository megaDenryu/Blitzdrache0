//! 部品のプレハブMap: 組んだ建物が置いた部品を、部品IDから引ける部品のプレハブの表にしたもの。同じ部品を複数の建物が置いても、部品のプレハブは1つだけ組む。

use std::collections::BTreeMap;

use blitz_assembly::部品ID;
use blitz_asset_compiler::恒等の姿勢で組んだ建物;

use crate::{見た目のプレハブの書き出しError, 部品のプレハブ};

/// 部品のプレハブMapとは、組んだ建物が置いた部品1種類ごとの部品のプレハブを、部品IDから引ける表にしたもののことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 部品のプレハブMap {
    map: BTreeMap<部品ID, 部品のプレハブ>,
}

impl 部品のプレハブMap {
    /// 組んだ建物の全部が置いた部品を、部品IDの重なりを除いて1つずつ組む。
    pub(crate) fn try_from組んだ建物list(建物list: &[恒等の姿勢で組んだ建物]) -> Result<Self, 見た目のプレハブの書き出しError> {
        let mut map = BTreeMap::new();
        for 部品 in 建物list.iter().flat_map(|建物| 建物.使う部品list()) {
            if !map.contains_key(部品.部品()) {
                map.insert(部品.部品().clone(), 部品のプレハブ::try_from組んだ建物の部品(部品)?);
            }
        }
        Ok(Self { map })
    }

    /// 部品IDの部品のプレハブ。置かれていない部品なら無い。
    pub(crate) fn find(&self, 部品: &部品ID) -> Option<&部品のプレハブ> {
        self.map.get(部品)
    }

    /// 部品IDの順に、全部の部品のプレハブを返す。
    pub(crate) fn iter(&self) -> impl Iterator<Item = &部品のプレハブ> {
        self.map.values()
    }
}
