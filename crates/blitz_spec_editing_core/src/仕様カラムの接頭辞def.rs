//! 仕様カラムの接頭辞: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

/// 仕様カラムの接頭辞とは、列の値の前に付ける文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様カラムの接頭辞 {
    文字列: String,
}

impl M不変Data for 仕様カラムの接頭辞 {}
impl MValueObject for 仕様カラムの接頭辞 {}

impl 仕様カラムの接頭辞 {
    /// 文字列から仕様カラムの接頭辞を作る。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
