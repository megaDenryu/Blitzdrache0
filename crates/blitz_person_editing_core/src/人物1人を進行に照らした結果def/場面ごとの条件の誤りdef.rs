//! 場面ごとの条件の誤り: 進行の定義の番号へ変換できず、判定から外した場面と、その誤り。

use blitz_design::{MValueObject, M不変Data};

use super::場面の番号def::場面の番号;
use crate::{場面の条件の誤り, 空でないList};

/// 場面ごとの条件の誤りとは、場面の条件を進行の定義の番号へ変換できなかった場面の番号と、見つかった誤りの全部のことである。誤りのある場面は、時点ごとの判定と場面の警告に入らない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 場面ごとの条件の誤り {
    場面: 場面の番号,
    誤りlist: 空でないList<場面の条件の誤り>,
}

impl M不変Data for 場面ごとの条件の誤り {}
impl MValueObject for 場面ごとの条件の誤り {}

impl 場面ごとの条件の誤り {
    pub(super) fn new(場面: 場面の番号, 誤りlist: 空でないList<場面の条件の誤り>) -> Self {
        Self { 場面, 誤りlist }
    }

    /// 判定から外した場面の番号。
    pub fn 場面(&self) -> 場面の番号 {
        self.場面
    }

    /// 見つかった誤り。1件以上ある。
    pub fn 誤りlist(&self) -> &空でないList<場面の条件の誤り> {
        &self.誤りlist
    }
}
