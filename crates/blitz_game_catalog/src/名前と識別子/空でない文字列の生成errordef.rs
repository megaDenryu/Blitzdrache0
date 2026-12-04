//! 空でない文字列の生成Error: 名前か不変の識別子にする文字列が空であること。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 空でない文字列の生成Errorとは、名前か不変の識別子にする文字列が空であることである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 空でない文字列の生成Error;

impl M不変Data for 空でない文字列の生成Error {}
impl MValueObject for 空でない文字列の生成Error {}

impl fmt::Display for 空でない文字列の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "名前または不変の識別子に使う文字列が空である")
    }
}

impl std::error::Error for 空でない文字列の生成Error {}
