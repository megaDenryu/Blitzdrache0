//! 型の分量の記録の一覧。型の所在(定義ファイルと型名の組)から記録を引く。同じ型の記録が2つあるときは、先の記録を使い、後の記録を重なりとして返す。

use std::collections::BTreeMap;

use super::error::記録の行の読み取りError;
use super::型の分量の記録def::型の分量の記録;
use crate::型の分量::型の所在;

pub struct 型の分量の記録List {
    記録表: BTreeMap<型の所在, 型の分量の記録>,
}

impl 型の分量の記録List {
    pub const fn empty() -> Self {
        Self { 記録表: BTreeMap::new() }
    }

    pub fn try_追加する(&mut self, 記録: 型の分量の記録) -> Result<(), 記録の行の読み取りError> {
        if self.記録表.contains_key(記録.所在()) {
            return Err(記録の行の読み取りError::記録が重なる { 先: 記録.所在().to_string() });
        }
        self.記録表.insert(記録.所在().clone(), 記録);
        Ok(())
    }

    pub fn find所在の記録(&self, 所在: &型の所在) -> Option<&型の分量の記録> {
        self.記録表.get(所在)
    }

    pub fn 記録一覧(&self) -> impl Iterator<Item = &型の分量の記録> {
        self.記録表.values()
    }
}
