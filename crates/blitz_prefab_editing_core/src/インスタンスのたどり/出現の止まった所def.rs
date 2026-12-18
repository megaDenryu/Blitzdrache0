//! @explain @contract 出現の止まった所: 出現の木のたどりが止まった所を名指す値。止まった所をどう扱うかは、呼ぶ側(画面は印を出し、書き出しは断る)が決める。

use blitz_design::{MValueObject, M不変Data};

use super::出現の止まった理由kind::出現の止まった理由Kind;
use super::出現の番号def::出現の番号;

/// @proof 出現の止まった所とは、出現の木で止まった出現のうち、止まった理由を持ついちばん内側の出現と、その止まった理由の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 出現の止まった所 {
    出現: 出現の番号,
    理由: 出現の止まった理由Kind,
}

impl M不変Data for 出現の止まった所 {}
impl MValueObject for 出現の止まった所 {}

impl 出現の止まった所 {
    // @explain @contract 止まった出現と、止まった理由から作る。作るのは出現の木だけである。
    pub(super) const fn from出現と理由(出現: 出現の番号, 理由: 出現の止まった理由Kind) -> Self {
        Self { 出現, 理由 }
    }

    pub const fn 出現(&self) -> 出現の番号 {
        self.出現
    }

    pub const fn 理由(&self) -> 出現の止まった理由Kind {
        self.理由
    }
}
