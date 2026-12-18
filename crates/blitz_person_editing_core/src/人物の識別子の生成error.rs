//! @explain 人物の識別子を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

/// @explain 人物の識別子の生成Errorとは、人物の識別子を、小文字の16進とハイフンの36文字(8-4-4-4-12)でない文字列から作ろうとした失敗のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("人物の識別子は小文字の16進とハイフンの36文字(8-4-4-4-12)で書く: {文字列}")]
pub struct 人物の識別子の生成Error {
    文字列: String,
}

impl M不変Data for 人物の識別子の生成Error {}
impl MValueObject for 人物の識別子の生成Error {}

impl 人物の識別子の生成Error {
    pub(crate) fn from文字列(文字列: String) -> Self {
        Self { 文字列 }
    }
}
