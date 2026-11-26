//! 自動保存のファイルが復旧の候補になる名前か、保存済み用の名前かを表す値。

use blitz_design::{MValueObject, M不変Data};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 自動保存の名前 {
    復旧の候補,
    保存済み,
}

impl M不変Data for 自動保存の名前 {}
impl MValueObject for 自動保存の名前 {}
