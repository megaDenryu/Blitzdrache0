//! 変える手: 動機の核を、ある種類の手で変えたときの様子を表す、種類と中身の組。

use blitz_design::{MValueObject, M不変Data};

use crate::{変える手Kind, 空でない文字列};

/// 変える手とは、人物が動機の核を、ある種類の手で変えたときの様子を、1件の文で書いたもののことである。種類と中身の組であり、中身は空でない文字列(改行を含んでよい)である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 変える手 {
    種類: 変える手Kind,
    中身: 空でない文字列,
}

impl M不変Data for 変える手 {}
impl MValueObject for 変える手 {}

impl 変える手 {
    /// 種類と中身から作る。
    pub fn new(種類: 変える手Kind, 中身: 空でない文字列) -> Self {
        Self { 種類, 中身 }
    }

    /// 手の種類。
    pub fn 種類(&self) -> 変える手Kind {
        self.種類
    }

    /// その手で変えたときの様子の文。
    pub fn 中身(&self) -> &空でない文字列 {
        &self.中身
    }
}
