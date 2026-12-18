//! @explain 閉じるときの未保存の変更の扱い。
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// @explain 未保存の変更の扱いとは、閉じるときに未保存なら断るか捨てるかの指定のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 未保存の変更の扱い {
    /// @explain 保存していない変更があれば閉じない。
    #[default]
    未保存なら断る,
    /// @explain 保存していない変更を捨てて閉じる。
    未保存なら捨てる,
}
impl M不変Data for 未保存の変更の扱い {}
impl MValueObject for 未保存の変更の扱い {}
