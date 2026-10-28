//! 仕様シートの共用体名: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様シートの共用体名とは、仕様シートが対応する判別共用体の名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様シートの共用体名 {
    文字列: String,
}

impl M不変Data for 仕様シートの共用体名 {}
impl MValueObject for 仕様シートの共用体名 {}

impl 仕様シートの共用体名 {
    /// 文字列から仕様シートの共用体名を作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
