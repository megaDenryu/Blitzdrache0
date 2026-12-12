//! 差し込み口の条件に選べる trait の識別子と表示名。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{ゲームの物のtraitの不変の識別子, ゲームの物のtraitの名前};

/// ゲームの物のtraitの記述とは、目録に載る trait の不変の識別子と名前の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ゲームの物のtraitの記述 {
    識別子: ゲームの物のtraitの不変の識別子,
    名前: ゲームの物のtraitの名前,
}

impl M不変Data for ゲームの物のtraitの記述 {}
impl MValueObject for ゲームの物のtraitの記述 {}

impl ゲームの物のtraitの記述 {
    /// 検査済みの識別子と表示名を組にする。
    pub fn from識別子と名前(識別子: ゲームの物のtraitの不変の識別子, 名前: ゲームの物のtraitの名前) -> Self {
        Self { 識別子, 名前 }
    }

    /// 名前を変えても変わらない識別子。
    pub fn 識別子(&self) -> &ゲームの物のtraitの不変の識別子 {
        &self.識別子
    }

    /// 利用者へ見せる名前。
    pub fn 名前(&self) -> &ゲームの物のtraitの名前 {
        &self.名前
    }
}
