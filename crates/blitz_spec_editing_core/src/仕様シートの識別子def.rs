//! 仕様シートの識別子: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様シートの識別子とは、仕様シートをほかのシートと区別する文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様シートの識別子 {
    文字列: String,
}

impl M不変Data for 仕様シートの識別子 {}
impl MValueObject for 仕様シートの識別子 {}

impl 仕様シートの識別子 {
    /// 文字列から仕様シートの識別子を作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
