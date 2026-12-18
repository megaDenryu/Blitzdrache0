//! @explain ゲームのコンポーネントの宣言: derive が生成する、ゲームのコンポーネント1つの不変の識別子と名前と欄の宣言の列。記述へ変換するときに、空の識別子や名前・欄の値の宣言や範囲のエラー・欄の名前と旧名の重なりをエラーとして弾く。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームのコンポーネントの不変の識別子, ゲームのコンポーネントの記述, コンポーネントの欄の宣言, 型の名前, 目録に載せる型の宣言の変換Error};

/// @proof ゲームのコンポーネントの宣言とは、derive が書いた、ゲームのコンポーネント1つの不変の識別子と名前と欄の宣言の列の、検査する前の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct ゲームのコンポーネントの宣言 {
    不変の識別子: &'static str,
    名前: &'static str,                          // 名前を指定しなければ不変の識別子と同じ
    欄の宣言list: Vec<コンポーネントの欄の宣言>, // struct の欄の順
}

impl M不変Data for ゲームのコンポーネントの宣言 {}
impl MValueObject for ゲームのコンポーネントの宣言 {}

impl ゲームのコンポーネントの宣言 {
    /// @explain 不変の識別子から作る。名前は不変の識別子と同じにし、欄は持たない。
    pub fn from不変の識別子(不変の識別子: &'static str) -> Self {
        Self {
            不変の識別子,
            名前: 不変の識別子,
            欄の宣言list: Vec::new(),
        }
    }

    /// @explain 利用者へ見せる名前を置き換えた宣言。
    #[must_use]
    pub fn with名前(self, 名前: &'static str) -> Self {
        Self { 名前, ..self }
    }

    /// @explain 欄の宣言を struct の欄の順の最後に1つ足した宣言。
    #[must_use]
    pub fn with欄(mut self, 欄: コンポーネントの欄の宣言) -> Self {
        self.欄の宣言list.push(欄);
        self
    }

    /// @explain @contract 記述へ変換する。識別子か名前が空か、欄の型が返した値の宣言か欄の範囲が合わないか、欄の名前と旧名が重なればエラーを返す。
    pub fn try_intoゲームのコンポーネントの記述(self) -> Result<ゲームのコンポーネントの記述, 目録に載せる型の宣言の変換Error> {
        let Self { 不変の識別子, 名前, 欄の宣言list } = self;
        let 欄の記述list = 欄の宣言list.into_iter().map(コンポーネントの欄の宣言::try_into欄の記述).collect::<Result<Vec<_>, _>>()?;
        let 記述 = ゲームのコンポーネントの記述::try_from識別子と名前と欄の記述list(ゲームのコンポーネントの不変の識別子::try_from文字列(不変の識別子.to_owned())?, 型の名前::try_from文字列(名前.to_owned())?, 欄の記述list)?;
        Ok(記述)
    }
}
