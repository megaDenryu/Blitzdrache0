//! 消した骨の重みの移し先の行: 消した骨の重みの移し先Mapの1行。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断8。

use blitz_design::{MValueObject, M不変Data};

use super::消した骨の重みの移し先;
use crate::骨の識別子;

/// 消した骨の重みの移し先の行とは、消した骨の識別子と、その骨の重みの移し先の組であり、消した骨の重みの移し先Mapの1行のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 消した骨の重みの移し先の行 {
    消した骨: 骨の識別子,
    移し先: 消した骨の重みの移し先,
}

impl M不変Data for 消した骨の重みの移し先の行 {}
impl MValueObject for 消した骨の重みの移し先の行 {}

impl 消した骨の重みの移し先の行 {
    /// 消した骨と、その骨の重みの移し先から作る。
    pub fn from消した骨と移し先(消した骨: 骨の識別子, 移し先: 消した骨の重みの移し先) -> Self {
        Self { 消した骨, 移し先 }
    }

    /// 消した骨の識別子。
    pub fn 消した骨(&self) -> 骨の識別子 {
        self.消した骨
    }

    /// 消した骨の重みの移し先。
    pub fn 移し先(&self) -> 消した骨の重みの移し先 {
        self.移し先
    }
}
