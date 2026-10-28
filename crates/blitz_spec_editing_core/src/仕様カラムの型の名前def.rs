//! 仕様カラムの型の名前: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様カラムの型の名前とは、列が持つ値の型の名前のことである。組み込みの型の名前か、同じ仕様シートが定義する値オブジェクトの名前のどちらかである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様カラムの型の名前 {
    文字列: String,
}

impl M不変Data for 仕様カラムの型の名前 {}
impl MValueObject for 仕様カラムの型の名前 {}

impl 仕様カラムの型の名前 {
    /// 文字列から仕様カラムの型の名前を作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
