//! 章の番号の範囲: 名前を番号へ解いた、条件の章の指定。

use blitz_design::{MValueObject, M不変Data};

use crate::{章の番号, 章の番号の範囲の生成Error};

/// 章の番号の範囲とは、条件が合う章を、始まりの章と終わりの章の両端を含めて番号で指す値のことである。省いた端は果てまでを表し、両方を省いた範囲は、どの章にも合う。始まりが終わりより後の範囲は作れない。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct 章の番号の範囲 {
    始まり: Option<章の番号>,
    終わり: Option<章の番号>,
}

impl M不変Data for 章の番号の範囲 {}
impl MValueObject for 章の番号の範囲 {}

impl 章の番号の範囲 {
    /// 始まりと終わりから作る。始まりが終わりより後なら断る。
    pub fn try_new(始まり: Option<章の番号>, 終わり: Option<章の番号>) -> Result<Self, 章の番号の範囲の生成Error> {
        match (始まり, 終わり) {
            (Some(始まりの番号), Some(終わりの番号)) if 始まりの番号 > 終わりの番号 => Err(章の番号の範囲の生成Error::始まりが終わりより後 {
                始まり: 始まりの番号,
                終わり: 終わりの番号,
            }),
            _ => Ok(Self { 始まり, 終わり }),
        }
    }

    /// 始まりの章。省いていれば無い。
    pub fn 始まり(&self) -> Option<章の番号> {
        self.始まり
    }

    /// 終わりの章。省いていれば無い。
    pub fn 終わり(&self) -> Option<章の番号> {
        self.終わり
    }

    /// 章が範囲に入るか。
    pub fn 含むか(&self, 章: 章の番号) -> bool {
        self.始まり.is_none_or(|始まり| 始まり <= 章) && self.終わり.is_none_or(|終わり| 章 <= 終わり)
    }
}
