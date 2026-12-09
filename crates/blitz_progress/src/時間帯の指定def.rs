//! 時間帯の指定: 名前を番号へ解いた、条件の時間帯の指定。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の指定の生成Error, 時間帯の番号};

/// 時間帯の指定とは、条件が合う時間帯を、どの時間帯でもよいか、時間帯の番号の集まりのどれかで指す値のことである。「次のどれか」の集まりは1件以上を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 時間帯の指定 {
    内側: 内側の指定,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum 内側の指定 {
    どの時間帯でもよい,
    次のどれか(BTreeSet<時間帯の番号>),
}

impl M不変Data for 時間帯の指定 {}
impl MValueObject for 時間帯の指定 {}

impl Default for 時間帯の指定 {
    fn default() -> Self {
        Self::どの時間帯でもよい()
    }
}

impl 時間帯の指定 {
    /// どの時間帯でも合う指定。
    pub fn どの時間帯でもよい() -> Self {
        Self { 内側: 内側の指定::どの時間帯でもよい }
    }

    /// 時間帯の番号の List から、その番号のどれかに合う指定を作る。重なった番号は1つにまとめる。1件も無ければ断る。
    pub fn try_from番号list(番号list: Vec<時間帯の番号>) -> Result<Self, 時間帯の指定の生成Error> {
        if 番号list.is_empty() {
            return Err(時間帯の指定の生成Error::番号が1つも無い);
        }
        Ok(Self {
            内側: 内側の指定::次のどれか(番号list.into_iter().collect()),
        })
    }

    /// 時間帯が指定に合うか。
    pub fn 合うか(&self, 時間帯: 時間帯の番号) -> bool {
        match &self.内側 {
            内側の指定::どの時間帯でもよい => true,
            内側の指定::次のどれか(番号set) => 番号set.contains(&時間帯),
        }
    }

    /// 「次のどれか」の指定なら、並べた時間帯の番号。どの時間帯でもよい指定なら無い。
    pub fn 指定された番号set(&self) -> Option<&BTreeSet<時間帯の番号>> {
        match &self.内側 {
            内側の指定::どの時間帯でもよい => None,
            内側の指定::次のどれか(番号set) => Some(番号set),
        }
    }
}
