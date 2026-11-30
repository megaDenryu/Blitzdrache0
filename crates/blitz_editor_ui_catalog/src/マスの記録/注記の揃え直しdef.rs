//! 注記の揃え直し: マスの注記を、前のフレームの記録へ揃えるために、もう1回描く必要があるかの区別。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::再描画の要求;

/// 注記の揃え直しとは、マスの注記が記録から変わったため、注記を揃えるためにもう1回描く必要があるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 注記の揃え直し {
    /// 注記を揃えるために、もう1回描く。
    揃え直す,
    /// 注記は揃っている。
    揃え直さない,
}
impl M不変Data for 注記の揃え直し {}
impl MValueObject for 注記の揃え直し {}

impl 注記の揃え直し {
    /// 次の描画の予定へ届ける再描画の要求。揃え直すときは直ちに描き直し、揃え直さないときは求めない。
    pub(crate) fn to再描画の要求(self) -> 再描画の要求 {
        match self {
            Self::揃え直す => 再描画の要求::直ちに,
            Self::揃え直さない => 再描画の要求::要求なし,
        }
    }
}
