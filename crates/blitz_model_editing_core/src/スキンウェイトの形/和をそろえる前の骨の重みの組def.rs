//! 和をそろえる前の骨の重みの組: 骨1本の識別子と、その骨の、和をそろえる前の重みの組。

use blitz_design::{MValueObject, M不変Data};

use super::和をそろえる前の重み;
use crate::骨の識別子;

/// 和をそろえる前の骨の重みの組とは、骨1本の識別子と、その骨の和をそろえる前の重みの組のことである。`スキンウェイト::try_from和をそろえる前の骨の重みの組list` が、この組の列の和を1にそろえて、スキンウェイトにする。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 和をそろえる前の骨の重みの組 {
    骨: 骨の識別子,
    重み: 和をそろえる前の重み,
}

impl M不変Data for 和をそろえる前の骨の重みの組 {}
impl MValueObject for 和をそろえる前の骨の重みの組 {}

impl 和をそろえる前の骨の重みの組 {
    /// 骨と、和をそろえる前の重みから、組を作る。
    pub fn from骨と重み(骨: 骨の識別子, 重み: 和をそろえる前の重み) -> Self {
        Self { 骨, 重み }
    }

    /// 骨の識別子。
    pub fn 骨(&self) -> 骨の識別子 {
        self.骨
    }

    /// 骨の、和をそろえる前の重み。
    pub fn 重み(&self) -> 和をそろえる前の重み {
        self.重み
    }
}
