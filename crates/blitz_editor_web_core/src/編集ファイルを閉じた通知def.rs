//! 閉じた編集ファイルを識別する通知。
use crate::{起動の印, 開いている編集ファイルの識別子の番号};
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 編集ファイルを閉じた通知とは、閉じた編集ファイルの起動の印と識別子の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 編集ファイルを閉じた通知 {
    起動の印: 起動の印,
    識別子: 開いている編集ファイルの識別子の番号,
}
impl M不変Data for 編集ファイルを閉じた通知 {}
impl MValueObject for 編集ファイルを閉じた通知 {}
impl 編集ファイルを閉じた通知 {
    /// 起動の印と閉じた識別子から作る。
    pub fn new(起動の印: 起動の印, 識別子: 開いている編集ファイルの識別子の番号) -> Self {
        Self { 起動の印, 識別子 }
    }
}
