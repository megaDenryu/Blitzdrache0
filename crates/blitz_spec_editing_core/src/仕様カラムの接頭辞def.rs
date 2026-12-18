//! @purpose 仕様カラムの接頭辞: 仕様の構築で、同じ文字列の欄どうしを型で区別するための値。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様カラムの接頭辞 {
    文字列: String,
}

impl M不変Data for 仕様カラムの接頭辞 {}
impl MValueObject for 仕様カラムの接頭辞 {}

impl 仕様カラムの接頭辞 {
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub(crate) fn into文字列(self) -> String {
        self.文字列
    }
}
