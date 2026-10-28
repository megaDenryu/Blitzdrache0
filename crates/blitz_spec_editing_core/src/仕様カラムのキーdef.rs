//! 仕様カラムのキー: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様カラムのキーとは、仕様バリアントの行が列の値を指すときに使う、列の名前のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様カラムのキー {
    文字列: String,
}

impl M不変Data for 仕様カラムのキー {}
impl MValueObject for 仕様カラムのキー {}

impl 仕様カラムのキー {
    /// 文字列から仕様カラムのキーを作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
