//! @explain 塊の識別子と、その塊のバイト列があるファイル内の範囲を持つ。

use blitz_design::{MValueObject, M不変Data};

use super::ファイル内の範囲def::ファイル内の範囲;
use crate::塊の識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 塊の位置 {
    識別子: 塊の識別子,
    範囲: ファイル内の範囲,
}

impl M不変Data for 塊の位置 {}
impl MValueObject for 塊の位置 {}

impl 塊の位置 {
    pub(super) fn from識別子と範囲(識別子: 塊の識別子, 範囲: ファイル内の範囲) -> Self {
        Self { 識別子, 範囲 }
    }

    pub(super) fn 識別子(self) -> 塊の識別子 {
        self.識別子
    }

    pub(super) fn 範囲(self) -> ファイル内の範囲 {
        self.範囲
    }
}
