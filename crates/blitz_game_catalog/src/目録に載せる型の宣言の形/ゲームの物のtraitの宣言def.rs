//! @explain trait に付けた属性マクロが生成する、識別子と表示名の宣言。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームの物のtraitの不変の識別子, ゲームの物のtraitの名前, ゲームの物のtraitの記述, 目録に載せる型の宣言の変換Error};

/// @proof ゲームの物のtraitの宣言とは、属性マクロが生成した、検査する前の trait の識別子と名前の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲームの物のtraitの宣言 {
    不変の識別子: &'static str,
    名前: &'static str,
}

impl M不変Data for ゲームの物のtraitの宣言 {}
impl MValueObject for ゲームの物のtraitの宣言 {}

impl ゲームの物のtraitの宣言 {
    /// @explain 属性に書いた識別子と名前から宣言を作る。
    pub fn from不変の識別子と名前(不変の識別子: &'static str, 名前: &'static str) -> Self {
        Self { 不変の識別子, 名前 }
    }

    /// @explain @contract 識別子と名前を検査して記述へ変換する。
    pub(super) fn try_intoゲームの物のtraitの記述(self) -> Result<ゲームの物のtraitの記述, 目録に載せる型の宣言の変換Error> {
        let 識別子 = ゲームの物のtraitの不変の識別子::try_from文字列(self.不変の識別子.to_owned())?;
        let 名前 = ゲームの物のtraitの名前::try_from文字列(self.名前.to_owned())?;
        Ok(ゲームの物のtraitの記述::from識別子と名前(識別子, 名前))
    }
}
