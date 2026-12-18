//! @explain 復旧の候補で保存先が自動保存より新しいかを表す、更新時刻の比較結果。
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 保存先と自動保存の更新順 {
    保存先のほうが新しい,
    保存先が新しくない,
}
impl M不変Data for 保存先と自動保存の更新順 {}
impl MValueObject for 保存先と自動保存の更新順 {}
