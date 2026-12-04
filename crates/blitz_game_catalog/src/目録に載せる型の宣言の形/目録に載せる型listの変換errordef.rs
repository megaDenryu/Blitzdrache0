//! 目録に載せる型Listの変換Error: 目録に載せる型の一覧から目録を作れない理由。記述へ変換できなかった宣言があればその全部を、無ければ目録の生成でエラーになった理由を持つ。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{目録の生成Error, 記述にできなかった宣言};

/// 目録に載せる型Listの変換Errorとは、目録に載せる型の一覧から目録を作れない理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 目録に載せる型Listの変換Error {
    /// 記述へ変えられなかった宣言がある。中身は、変えられなかった宣言の全部を一覧の順に並べた列である。
    宣言を記述にできない(Vec<記述にできなかった宣言>),
    /// 記述はそろったが、目録の生成でエラーになった(不変の識別子が重なる・欄が目録に無い相手を求める)。
    目録を作れない(目録の生成Error),
}

impl M不変Data for 目録に載せる型Listの変換Error {}
impl MValueObject for 目録に載せる型Listの変換Error {}

impl fmt::Display for 目録に載せる型Listの変換Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::宣言を記述にできない(宣言list) => {
                write!(f, "目録に載せる型のうち {} 個の宣言を記述にできない", 宣言list.len())?;
                宣言list.iter().try_for_each(|宣言| write!(f, "\n{宣言}"))
            }
            Self::目録を作れない(理由) => write!(f, "目録を作れない: {理由}"),
        }
    }
}

impl std::error::Error for 目録に載せる型Listの変換Error {}
