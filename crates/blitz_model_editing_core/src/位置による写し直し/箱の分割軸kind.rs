//! @explain 箱の木を分ける座標軸。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, ローカル, 位置};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 箱の分割軸Kind {
    横,
    縦,
    奥行き,
}

impl M不変Data for 箱の分割軸Kind {}
impl MValueObject for 箱の分割軸Kind {}

impl 箱の分割軸Kind {
    pub(super) fn 成分(self, 位置: 位置<ローカル>) -> メートル {
        match self {
            Self::横 => 位置.x(),
            Self::縦 => 位置.y(),
            Self::奥行き => 位置.z(),
        }
    }
}
