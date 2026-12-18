//! @explain @contract ゲームの物の型の宣言: derive が生成する、ゲームの物の型1つの不変の識別子と名前と欄の宣言の列。記述へ変換するときに、空の識別子や名前・欄の名前と旧名の重なりをエラーとして弾く。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームの物のtraitの不変の識別子, ゲームの物の型の不変の識別子, ゲームの物の型の欄の宣言, ゲームの物の型の記述, 型の名前, 目録に載せる型の宣言の変換Error};

/// @proof ゲームの物の型の宣言とは、derive が書いた、ゲームの物の型1つの不変の識別子と名前と欄の宣言の列の、検査する前の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲームの物の型の宣言 {
    不変の識別子: &'static str,
    名前: &'static str,                          // 名前を指定しなければ不変の識別子と同じ
    欄の宣言list: Vec<ゲームの物の型の欄の宣言>, // struct の欄の順
    実装するtraitの識別子list: Vec<&'static str>,
}

impl M不変Data for ゲームの物の型の宣言 {}
impl MValueObject for ゲームの物の型の宣言 {}

impl ゲームの物の型の宣言 {
    /// @explain 不変の識別子から作る。名前は不変の識別子と同じにし、欄は持たない。
    pub fn from不変の識別子(不変の識別子: &'static str) -> Self {
        Self {
            不変の識別子,
            名前: 不変の識別子,
            欄の宣言list: Vec::new(),
            実装するtraitの識別子list: Vec::new(),
        }
    }

    /// @explain 利用者へ見せる名前を置き換えた宣言。
    #[must_use]
    pub fn with名前(self, 名前: &'static str) -> Self {
        Self { 名前, ..self }
    }

    /// @explain 欄の宣言を struct の欄の順の最後に1つ足した宣言。
    #[must_use]
    pub fn with欄(mut self, 欄: ゲームの物の型の欄の宣言) -> Self {
        self.欄の宣言list.push(欄);
        self
    }

    /// @explain 実装する trait の識別子を、宣言の列の末尾に1つ足した宣言。
    #[must_use]
    pub fn with実装するtrait(mut self, 不変の識別子: &'static str) -> Self {
        self.実装するtraitの識別子list.push(不変の識別子);
        self
    }

    /// @explain @contract 記述へ変換する。識別子か名前か欄の名前が空か、欄の名前と旧名が重なればエラーを返す。
    pub fn try_intoゲームの物の型の記述(self) -> Result<ゲームの物の型の記述, 目録に載せる型の宣言の変換Error> {
        let Self {
            不変の識別子,
            名前,
            欄の宣言list,
            実装するtraitの識別子list,
        } = self;
        let 欄list = 欄の宣言list.into_iter().map(ゲームの物の型の欄の宣言::try_intoゲームの物の型の欄).collect::<Result<Vec<_>, _>>()?;
        let 実装するtraitの識別子list = 実装するtraitの識別子list
            .into_iter()
            .map(|識別子| ゲームの物のtraitの不変の識別子::try_from文字列(識別子.to_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        let 記述 = ゲームの物の型の記述::try_from識別子と名前と欄list(ゲームの物の型の不変の識別子::try_from文字列(不変の識別子.to_owned())?, 型の名前::try_from文字列(名前.to_owned())?, 欄list, 実装するtraitの識別子list)?;
        Ok(記述)
    }
}
