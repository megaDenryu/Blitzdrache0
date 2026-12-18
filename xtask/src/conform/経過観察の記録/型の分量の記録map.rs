//! @explain 型の分量の記録のmap。型の所在(定義ファイルと型名の組)から記録を探す。同じ型の記録が2つあるときは、先の記録を使い、後の記録を重なりとして返す。

use std::collections::BTreeMap;

use super::error::記録の行のparseError;
use super::型の分量の記録def::型の分量の記録;
use crate::型の分量::型の所在;

pub struct 型の分量の記録Map {
    記録map: BTreeMap<型の所在, 型の分量の記録>,
}

impl 型の分量の記録Map {
    pub const fn empty() -> Self {
        Self { 記録map: BTreeMap::new() }
    }

    pub fn try_追加する(&mut self, 記録: 型の分量の記録) -> Result<(), 記録の行のparseError> {
        if self.記録map.contains_key(記録.所在()) {
            return Err(記録の行のparseError::記録が重なる { 先: 記録.所在().to_string() });
        }
        self.記録map.insert(記録.所在().clone(), 記録);
        Ok(())
    }

    pub fn find所在の記録(&self, 所在: &型の所在) -> Option<&型の分量の記録> {
        self.記録map.get(所在)
    }

    pub fn iter記録(&self) -> impl Iterator<Item = &型の分量の記録> {
        self.記録map.values()
    }
}
