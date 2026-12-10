//! 持ち込む先: 部分木を持ち込むコマンドが、部分木の根を足す場所。親と、親の子の列の中の位置である。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームオブジェクトの識別子, 兄弟の中の添字};

/// 持ち込む先とは、持ち込む部分木の根を足す、親のゲームオブジェクトと、親の子の列の中の位置のことである。位置は、親の子の数以下でなければならない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 持ち込む先 {
    親: ゲームオブジェクトの識別子,
    位置: 兄弟の中の添字,
}

impl M不変Data for 持ち込む先 {}
impl MValueObject for 持ち込む先 {}

impl 持ち込む先 {
    /// 親と位置から作る。
    pub const fn from親と位置(親: ゲームオブジェクトの識別子, 位置: 兄弟の中の添字) -> Self {
        Self { 親, 位置 }
    }

    /// 部分木の根の親。
    pub const fn 親(&self) -> ゲームオブジェクトの識別子 {
        self.親
    }

    /// 親の子の列の中の位置。
    pub const fn 位置(&self) -> 兄弟の中の添字 {
        self.位置
    }
}
