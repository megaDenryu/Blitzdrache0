//! 選択肢の欄の記述の生成Error: 選択肢の欄の記述を作れない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::選択肢の名前;

/// 選択肢の欄の記述の生成Errorとは、既定値と選べる名前の列から選択肢の欄の記述を作れない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 選択肢の欄の記述の生成Error {
    /// 選べる名前の列に、同じ名前が2つある。
    選べる名前が重なる(選択肢の名前),
    /// 既定値が選べる名前の列に無い。
    既定値が選べる名前に無い(選択肢の名前),
}

impl M不変Data for 選択肢の欄の記述の生成Error {}
impl MValueObject for 選択肢の欄の記述の生成Error {}

impl fmt::Display for 選択肢の欄の記述の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::選べる名前が重なる(名前) => write!(f, "選択肢の欄の選べる名前 {} が重なる", 名前.as文字列()),
            Self::既定値が選べる名前に無い(名前) => write!(f, "選択肢の欄の既定値 {} が選べる名前に無い", 名前.as文字列()),
        }
    }
}

impl std::error::Error for 選択肢の欄の記述の生成Error {}
