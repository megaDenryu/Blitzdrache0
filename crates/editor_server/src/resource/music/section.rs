//! 曲の節の型契約。曲構成とは、この節を並べたもののことである。
//!
//! 節がパターンを配列の位置でなく安定した名乗りで指すのは、パターンを1つ消したときに他の節の指す先を
//! 繰り上げ直す手当てを要求しないためである(参照: `_doc/設計/楽曲エディター.md`「判断8」)。

use serde::{Deserialize, Serialize};

use super::super::numeric_check::check整数が範囲内であること;
use super::super::validation_error::資源の確認Error;
use super::pattern_id::パターンID;
use super::pattern_roster::パターンの名簿;
use super::value_range::{曲の節の繰り返し回数の上限, 曲の節の繰り返し回数の下限};

/// 曲の節とは、1つのパターンを何回続けて鳴らすかの指定のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 曲の節 {
    #[cfg_attr(feature = "typescript", ts(type = "string"))]
    pub パターンの名乗り: パターンID,
    pub 繰り返し回数: u32,
}

impl 曲の節 {
    pub(super) fn check(&self, パターンの名簿: &パターンの名簿<'_>) -> Result<(), 資源の確認Error> {
        パターンの名簿.check名乗りが実在すること(&self.パターンの名乗り)?;
        check整数が範囲内であること("曲の節.繰り返し回数", i64::from(self.繰り返し回数), i64::from(曲の節の繰り返し回数の下限), i64::from(曲の節の繰り返し回数の上限))
    }
}
