//! 欄の記述: ゲームのコンポーネントの欄1つの、名前と旧名と、値の記述。

#[path = "欄の記述def/欄の記述の素データdef.rs"]
mod 欄の記述の素データdef;

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use crate::{コンポーネントの欄の値, 欄の値の記述, 欄の名前, 欄の名前と旧名};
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

    /// 欄の値の表(保存した名前から値への表)のうち、この欄の値を保存してある名前。今の名前、旧名の順に探して最初に見つかった名前であり、どの名前でも保存していなければ無い。
    pub fn find保存してある欄の名前(&self, 欄の値map: &BTreeMap<欄の名前, コンポーネントの欄の値>) -> Option<&欄の名前> {
        self.名前と旧名.iter名前と旧名().find(|名前| 欄の値map.contains_key(*名前))
    }

    /// 最初に見つかった名前のほかに、同じ欄の値を保存してある名前。今の名前の値と旧名の値が両方あるときや、旧名が2つとも保存してあるときの、使われないほうの名前である。
    pub fn iterほかに保存してある旧名<'a>(&'a self, 欄の値map: &'a BTreeMap<欄の名前, コンポーネントの欄の値>) -> impl Iterator<Item = &'a 欄の名前> {
        self.名前と旧名.iter名前と旧名().filter(|名前| 欄の値map.contains_key(*名前)).skip(1)
    }
}
