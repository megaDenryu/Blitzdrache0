//! 章の範囲: 場面の条件の章の指定。始まりの章と終わりの章の両端を含む。

use blitz_design::{MValueObject, M不変Data};

use crate::章の名前;

/// 章の範囲とは、場面が合う章を、始まりの章と終わりの章の両端を含めて指す値のことである。省いた端は果てまでを表し、両方を省いた範囲は、どの章にも合う。
/// 章の並びの中の前後は進行の定義が持ち、この値は名前だけを持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 章の範囲 {
    から: Option<章の名前>,
    まで: Option<章の名前>,
}

impl M不変Data for 章の範囲 {}
impl MValueObject for 章の範囲 {}

impl 章の範囲 {
    /// 始まりの章を置き換えた範囲。
    #[must_use]
    pub fn withから(self, から: 章の名前) -> Self {
        Self { から: Some(から), ..self }
    }

    /// 終わりの章を置き換えた範囲。
    #[must_use]
    pub fn withまで(self, まで: 章の名前) -> Self {
        Self { まで: Some(まで), ..self }
    }

    /// 始まりの章。省いていれば無い。
    pub fn から(&self) -> Option<&章の名前> {
        self.から.as_ref()
    }

    /// 終わりの章。省いていれば無い。
    pub fn まで(&self) -> Option<&章の名前> {
        self.まで.as_ref()
    }
}
