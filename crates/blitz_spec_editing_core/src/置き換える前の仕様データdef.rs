//! @explain @see 置き換える前の仕様データ: 置き換えのコマンドの取り消しの材料。置き換える前の仕様データの全体である(設計正本の判断3)。

use blitz_design::{MValueObject, M不変Data};

use crate::仕様データ;

/// @explain 置き換える前の仕様データとは、仕様データの置き換えのコマンドを取り消すための材料であり、置き換える前の仕様データの全体のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 置き換える前の仕様データ(仕様データ);

impl M不変Data for 置き換える前の仕様データ {}
impl MValueObject for 置き換える前の仕様データ {}

impl 置き換える前の仕様データ {
    pub(crate) fn new(置き換える前: 仕様データ) -> Self {
        Self(置き換える前)
    }

    pub(crate) fn into仕様データ(self) -> 仕様データ {
        self.0
    }
}
