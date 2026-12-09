//! 時間帯の指定: 名前を番号へ解いた、条件の時間帯の指定。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::時間帯の番号;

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

    /// 先頭の時間帯の番号と残りの時間帯の番号の List から、その番号のどれかに合う指定を作る。重なった番号は1つにまとめる。先頭を必ず取るので、番号が1つも無い指定は作れない。
    pub fn from次のどれか(先頭: 時間帯の番号, 残り: Vec<時間帯の番号>) -> Self {
        Self {
            内側: 内側の指定::次のどれか(std::iter::once(先頭).chain(残り).collect()),
        }
    }

    /// 時間帯が指定に合うか。
    pub fn 合うか(&self, 時間帯: 時間帯の番号) -> bool {
        match &self.内側 {
            内側の指定::どの時間帯でもよい => true,
            内側の指定::次のどれか(番号set) => 番号set.contains(&時間帯),
        }
    }
}
