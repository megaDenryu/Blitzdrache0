//! @explain 進行の定義を作れなかったときの失敗。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::名前の重なり;

/// @explain @contract 進行の定義の生成Errorとは、章の一覧か時間帯の一覧の中に同じ名前が重なっていて、進行の定義を作れなかった失敗のことである。重なった名前を全部並べ、1件以上を持つ。表示は1件ずつ行を分ける。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 進行の定義の生成Error {
    重なりlist: Vec<名前の重なり>,
}

impl M不変Data for 進行の定義の生成Error {}
impl MValueObject for 進行の定義の生成Error {}

impl 進行の定義の生成Error {
    // @contract 重なりが1件以上あることは、呼ぶ側が確認済みである。
    pub(crate) fn new(重なりlist: Vec<名前の重なり>) -> Self {
        Self { 重なりlist }
    }

    /// @explain @contract 重なった名前の全部。章の一覧の分が先で、時間帯の一覧の分が後である。
    pub fn 重なりlist(&self) -> &[名前の重なり] {
        &self.重なりlist
    }
}

impl fmt::Display for 進行の定義の生成Error {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "進行の定義の中で名前が重なっている({}件)", self.重なりlist.len())?;
        for 重なり in &self.重なりlist {
            write!(書き先, "\n{重なり}")?;
        }
        Ok(())
    }
}

impl std::error::Error for 進行の定義の生成Error {}
