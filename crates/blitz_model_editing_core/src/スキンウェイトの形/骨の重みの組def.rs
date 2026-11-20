//! 骨の重みの組: 骨1本と、その骨が頂点を動かす重みの組。

use blitz_design::{MValueObject, M不変Data};

use super::スキンの重み;
use crate::骨の識別子;

/// 骨の重みの組とは、骨1本の識別子と、その骨が頂点1つを動かすスキンの重みの組のことである。スキンウェイトは、この組を骨の識別子の順に並べた列である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 骨の重みの組 {
    骨: 骨の識別子,
    重み: スキンの重み,
}

impl M不変Data for 骨の重みの組 {}
impl MValueObject for 骨の重みの組 {}

impl 骨の重みの組 {
    /// 骨と重みから、骨の重みの組を作る。
    pub fn from骨と重み(骨: 骨の識別子, 重み: スキンの重み) -> Self {
        Self { 骨, 重み }
    }

    /// 骨の識別子。
    pub fn 骨(&self) -> 骨の識別子 {
        self.骨
    }

    /// 骨の重み。
    pub fn 重み(&self) -> スキンの重み {
        self.重み
    }
}
