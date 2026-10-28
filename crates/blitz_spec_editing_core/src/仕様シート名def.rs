//! 仕様シート名: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様シート名とは、利用者が仕様シートを見分けるために付ける名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様シート名 {
    文字列: String,
}

impl M不変Data for 仕様シート名 {}
impl MValueObject for 仕様シート名 {}

impl 仕様シート名 {
    /// 文字列から仕様シート名を作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
