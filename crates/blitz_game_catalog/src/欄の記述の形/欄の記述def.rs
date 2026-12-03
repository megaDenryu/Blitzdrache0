//! 欄の記述: ゲームのコンポーネントの欄1つの、名前と旧名と、値の記述。

#[path = "欄の記述def/欄の記述の素データdef.rs"]
mod 欄の記述の素データdef;

use blitz_design::{MValueObject, M不変Data};

use crate::{欄の値の記述, 欄の名前と旧名};
pub(crate) use 欄の記述の素データdef::欄の記述の素データ;

/// 欄の記述とは、ゲームのコンポーネントの欄1つの、名前と旧名と、値の種類・既定値・範囲・選択肢の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 欄の記述 {
    名前と旧名: 欄の名前と旧名,
    値の記述: 欄の値の記述,
}

impl M不変Data for 欄の記述 {}
impl MValueObject for 欄の記述 {}

impl 欄の記述 {
    /// 名前と旧名と、値の記述から作る。
    pub fn from名前と旧名と値の記述(名前と旧名: 欄の名前と旧名, 値の記述: 欄の値の記述) -> Self {
        Self { 名前と旧名, 値の記述 }
    }

    /// 名前と旧名。
    pub fn 名前と旧名(&self) -> &欄の名前と旧名 {
        &self.名前と旧名
    }

    /// 値の種類・既定値・範囲・選択肢。
    pub fn 値の記述(&self) -> &欄の値の記述 {
        &self.値の記述
    }
}
