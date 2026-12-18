//! @explain 持ち込む先: 部分木を持ち込むコマンドが、部分木の根を足す場所。親と、親の子の列の中の位置である。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームオブジェクトの木, ゲームオブジェクトの識別子, 兄弟の中の添字};

/// @explain @contract 持ち込む先とは、持ち込む部分木の根を足す、親のゲームオブジェクトと、親の子の列の中の位置のことである。位置は、親の子の数以下でなければならない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 持ち込む先 {
    親: ゲームオブジェクトの識別子,
    位置: 兄弟の中の添字,
}

impl M不変Data for 持ち込む先 {}
impl MValueObject for 持ち込む先 {}

impl 持ち込む先 {
    pub const fn from親と位置(親: ゲームオブジェクトの識別子, 位置: 兄弟の中の添字) -> Self {
        Self { 親, 位置 }
    }

    // @explain @purpose 木の中のゲームオブジェクトが今いる場所(親と、親の子の列の中の位置)。無いか、根なら None を返す。インスタンスを切り離すときに、コピーをインスタンスのいた場所へ足すために使う。
    pub(crate) fn findゲームオブジェクトの場所(木: &ゲームオブジェクトの木, ゲームオブジェクト: ゲームオブジェクトの識別子) -> Option<Self> {
        let 親 = 木.find親(ゲームオブジェクト)?;
        let 位置 = 木.find子list(親)?.iter().position(|子| *子 == ゲームオブジェクト)?;
        Some(Self::from親と位置(親, 兄弟の中の添字::from添字(位置)))
    }

    pub const fn 親(&self) -> ゲームオブジェクトの識別子 {
        self.親
    }

    pub const fn 位置(&self) -> 兄弟の中の添字 {
        self.位置
    }
}
