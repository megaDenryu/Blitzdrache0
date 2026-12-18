//! @explain @contract コンポーネントの欄の宣言: derive が生成する、ゲームのコンポーネントの欄1つの名前と旧名と、欄の型が返した値の宣言と、属性に書いた範囲。
//! 値の宣言を記述へ変換し、範囲を設定するのは記述へ変えるときである。欄の型の既定値と選択肢が合うか、既定値が範囲に入るか、範囲の端の単位が欄の値の種類に合うかを、そこで検査する。

use blitz_design::{MValueObject, M不変Data};

use super::欄の名前と旧名の宣言;
use crate::{欄の値の宣言, 欄の記述, 目録に載せる型の宣言の変換Error, 範囲の端の数};

/// @proof コンポーネントの欄の宣言とは、derive が書いた、ゲームのコンポーネントの欄1つの名前と旧名と値の宣言と範囲の、検査する前の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct コンポーネントの欄の宣言 {
    名前と旧名: 欄の名前と旧名の宣言,
    値の宣言: 欄の値の宣言, // 欄の型が返した、範囲を持たない宣言
    下限: Option<範囲の端の数>,
    上限: Option<範囲の端の数>,
}

impl M不変Data for コンポーネントの欄の宣言 {}
impl MValueObject for コンポーネントの欄の宣言 {}

impl コンポーネントの欄の宣言 {
    /// @explain 欄の名前と、欄の型が返した値の宣言から作る。旧名と範囲は持たない。
    pub fn from名前と値の宣言(名前: &'static str, 値の宣言: 欄の値の宣言) -> Self {
        Self {
            名前と旧名: 欄の名前と旧名の宣言::from名前(名前),
            値の宣言,
            下限: None,
            上限: None,
        }
    }

    #[must_use]
    pub fn with旧名(self, 旧名: &'static str) -> Self {
        Self {
            名前と旧名: self.名前と旧名.with旧名(旧名),
            ..self
        }
    }

    #[must_use]
    pub fn with下限(self, 下限: 範囲の端の数) -> Self {
        Self { 下限: Some(下限), ..self }
    }

    #[must_use]
    pub fn with上限(self, 上限: 範囲の端の数) -> Self {
        Self { 上限: Some(上限), ..self }
    }

    // @explain @contract 欄の記述へ変換する。名前か旧名が空か、値の宣言が記述にならないか、範囲を値の記述に設定できなければエラーを返す。
    pub(super) fn try_into欄の記述(self) -> Result<欄の記述, 目録に載せる型の宣言の変換Error> {
        let Self { 名前と旧名, 値の宣言, 下限, 上限 } = self;
        let 名前と旧名 = 名前と旧名.try_into欄の名前と旧名()?;
        let 欄 = 名前と旧名.名前().clone();
        let 値の記述 = 値の宣言.try_into欄の値の記述().map_err(|理由| 目録に載せる型の宣言の変換Error::欄の値の宣言が合わない { 欄: 欄.clone(), 理由 })?;
        let 値の記述 = 値の記述.try_with下限と上限(下限, 上限).map_err(|理由| 目録に載せる型の宣言の変換Error::欄の範囲が合わない { 欄, 理由 })?;
        Ok(欄の記述::from名前と旧名と値の記述(名前と旧名, 値の記述))
    }
}
