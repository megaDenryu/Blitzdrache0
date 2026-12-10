//! 保存の要求。基準の欄に、保存先が外で書き換えられていたときの扱いの欄を足した形である。
//! 通信の本文は、基準の欄(起動の印・識別子・更新番号)と同じ階層に外の書き換えの扱いを置く。扱いの欄が無い本文(基準だけの本文)は、書かずに断る扱いとして読む。基準だけを送る今の書き手の要求を、そのまま受けるためである。
use crate::{外の書き換えの扱いの表記, 基準};
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 保存する要求とは、照合する基準と、保存先が外で書き換えられていたときの扱いの組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 保存する要求 {
    #[serde(flatten)]
    基準: 基準,
    #[serde(default)]
    外の書き換えの扱い: 外の書き換えの扱いの表記,
}
impl M不変Data for 保存する要求 {}
impl MValueObject for 保存する要求 {}
impl 保存する要求 {
    /// 基準と外の書き換えの扱いから作る。
    pub fn new(基準: 基準, 外の書き換えの扱い: 外の書き換えの扱いの表記) -> Self {
        Self { 基準, 外の書き換えの扱い }
    }
    /// 照合する基準。
    pub fn 基準(&self) -> &基準 {
        &self.基準
    }
    /// 保存先が外で書き換えられていたときの扱い。
    pub fn 外の書き換えの扱い(&self) -> 外の書き換えの扱いの表記 {
        self.外の書き換えの扱い
    }
}
