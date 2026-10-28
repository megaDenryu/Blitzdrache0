//! 仕様シートの説明: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様シートの説明とは、仕様シートが何を表すかを述べる文のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様シートの説明 {
    文字列: String,
}

impl M不変Data for 仕様シートの説明 {}
impl MValueObject for 仕様シートの説明 {}

impl 仕様シートの説明 {
    /// 文字列から仕様シートの説明を作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
