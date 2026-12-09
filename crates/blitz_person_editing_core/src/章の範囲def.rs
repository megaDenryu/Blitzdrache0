//! 章の範囲: 場面の条件の章の指定。始まりの章と終わりの章の両端を含む。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::章の名前;

/// 章の範囲とは、場面が合う章を、始まりの章と終わりの章の両端を含めて指す値のことである。始まりの章を省くと最初の章から、終わりの章を省くと最後の章までを表し、両方を省いた範囲は、どの章にも合う。
/// 章の一覧の中での前後関係は進行の定義が持ち、この値は名前だけを持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 章の範囲 {
    始まりの章: Option<章の名前>,
    終わりの章: Option<章の名前>,
}

impl M不変Data for 章の範囲 {}
impl MValueObject for 章の範囲 {}

impl 章の範囲 {
    /// 始まりの章を置き換えた範囲。
    #[must_use]
    pub fn with始まりの章(self, 始まりの章: 章の名前) -> Self {
        Self {
            始まりの章: Some(始まりの章), ..self
        }
    }

    /// 終わりの章を置き換えた範囲。
    #[must_use]
    pub fn with終わりの章(self, 終わりの章: 章の名前) -> Self {
        Self {
            終わりの章: Some(終わりの章), ..self
        }
    }

    /// 始まりの章。省いていれば無い。
    pub fn 始まりの章(&self) -> Option<&章の名前> {
        self.始まりの章.as_ref()
    }

    /// 終わりの章。省いていれば無い。
    pub fn 終わりの章(&self) -> Option<&章の名前> {
        self.終わりの章.as_ref()
    }
}
