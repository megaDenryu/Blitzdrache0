//! ブラウザが書き込みの要求に付ける、見ていた状態の組。要求の受け手は、今の組と違う基準の要求を何も変えずに拒む。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断2」。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{編集ファイルの更新番号の値, 起動の印, 開いている編集ファイルの識別子の番号};

/// 基準とは、ブラウザが書き込みの要求に付ける、起動の印・開いている編集ファイルの識別子・編集ファイルの更新番号の組のことである。今の組と違えば、要求は拒まれる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 基準 {
    起動の印: 起動の印,
    識別子: 開いている編集ファイルの識別子の番号,
    版: 編集ファイルの更新番号の値,
}

impl M不変Data for 基準 {}
impl MValueObject for 基準 {}

impl 基準 {
    /// 起動の印と識別子の番号と版の番号から作る。
    pub fn new(起動の印: 起動の印, 識別子: 開いている編集ファイルの識別子の番号, 版: 編集ファイルの更新番号の値) -> Self {
        Self { 起動の印, 識別子, 版 }
    }

    /// 基準を作った起動の印。
    pub fn 起動の印(&self) -> &起動の印 {
        &self.起動の印
    }

    /// 開いている編集ファイルの識別子の番号。
    pub fn 識別子(&self) -> 開いている編集ファイルの識別子の番号 {
        self.識別子
    }

    /// 編集ファイルの更新番号の値。
    pub fn 版(&self) -> 編集ファイルの更新番号の値 {
        self.版
    }
}
