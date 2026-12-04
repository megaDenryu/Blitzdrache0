//! 型の範囲の持ち主と、その範囲を直接囲む外側の範囲の持ち主を結ぶ値。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::ゲームの物の型の不変の識別子;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

/// 型の範囲の持ち主とは、その範囲を始めるゲームオブジェクトの識別子と型、直接外側にある範囲の持ち主の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 型の範囲の持ち主 {
    識別子: ゲームオブジェクトの識別子,
    型: ゲームの物の型の不変の識別子,
    外側の持ち主: Option<ゲームオブジェクトの識別子>,
}

impl M不変Data for 型の範囲の持ち主 {}
impl MValueObject for 型の範囲の持ち主 {}

impl 型の範囲の持ち主 {
    pub(super) fn from識別子と型と外側の持ち主(識別子: ゲームオブジェクトの識別子, 型: ゲームの物の型の不変の識別子, 外側の持ち主: Option<ゲームオブジェクトの識別子>) -> Self {
        Self { 識別子, 型, 外側の持ち主 }
    }

    pub(crate) fn 識別子(&self) -> ゲームオブジェクトの識別子 {
        self.識別子
    }

    pub(crate) fn 型(&self) -> &ゲームの物の型の不変の識別子 {
        &self.型
    }

    pub(crate) fn 外側の持ち主(&self) -> Option<ゲームオブジェクトの識別子> {
        self.外側の持ち主
    }
}
