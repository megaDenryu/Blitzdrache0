//! @proof 時間帯の指定: 番号で表した、条件の時間帯の指定。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::時間帯の番号;

/// @proof 時間帯の指定とは、条件に合う時間帯を、「どの時間帯でもよい」か「1つ以上の時間帯の番号の集まり」のどちらかで表す値のことである。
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
    pub fn どの時間帯でもよい() -> Self {
        Self {
            内側: 内側の指定::どの時間帯でもよい
        }
    }

    /// @explain @contract 先頭の時間帯の番号と残りの時間帯の番号の List から、その番号のどれかに合う指定を作る。重なった番号は1つにまとめる。先頭を必ず取るので、番号が1つも無い指定は作れない。
    pub fn from番号list(先頭: 時間帯の番号, 残り: Vec<時間帯の番号>) -> Self {
        Self {
            内側: 内側の指定::次のどれか(std::iter::once(先頭).chain(残り).collect()),
        }
    }

    /// @explain 指定した時間帯の番号の集まり。「どの時間帯でもよい」なら None を返す。実行時のバイト列へ書く側と、番号が進行の定義の時間帯の数より小さいかを検査する側が読む。
    pub fn 番号set(&self) -> Option<&BTreeSet<時間帯の番号>> {
        match &self.内側 {
            内側の指定::どの時間帯でもよい => None,
            内側の指定::次のどれか(番号set) => Some(番号set),
        }
    }

    pub fn 合うか(&self, 時間帯: 時間帯の番号) -> bool {
        match &self.内側 {
            内側の指定::どの時間帯でもよい => true,
            内側の指定::次のどれか(番号set) => 番号set.contains(&時間帯),
        }
    }
}
