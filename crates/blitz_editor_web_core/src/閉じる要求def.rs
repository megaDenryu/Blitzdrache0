//! 基準と未保存の変更の扱いを運ぶ要求。
use crate::{基準, 未保存の変更の扱い};
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 閉じる要求とは、照合する基準と未保存の変更の扱いの組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 閉じる要求 {
    基準: 基準,
    #[serde(default)]
    未保存の変更の扱い: 未保存の変更の扱い,
}
impl M不変Data for 閉じる要求 {}
impl MValueObject for 閉じる要求 {}
impl 閉じる要求 {
    /// 基準と未保存の変更の扱いから作る。
    pub fn new(基準: 基準, 未保存の変更の扱い: 未保存の変更の扱い) -> Self {
        Self { 基準, 未保存の変更の扱い }
    }
    /// 照合する基準。
    pub fn 基準(&self) -> &基準 {
        &self.基準
    }
    /// 未保存なら断るか捨てるか。
    pub fn 未保存の変更の扱い(&self) -> 未保存の変更の扱い {
        self.未保存の変更の扱い
    }
}
