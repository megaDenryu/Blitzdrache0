//! コンポーネントの欄の宣言: derive が書く、ゲームのコンポーネントの欄1つの名前と旧名と、欄の型が答えた値の記述と、属性に書いた範囲。
//! 範囲を値の記述へ置くのは記述へ変えるときであり、欄の型の既定値が範囲に入るかと、範囲を持てる種類の欄かをそこで確かめる。

use blitz_design::{MValueObject, M不変Data};

use crate::{欄の値の記述, 欄の名前, 欄の名前と旧名, 欄の記述, 目録に載せる型の宣言の変換Error, 範囲の端の数};

/// コンポーネントの欄の宣言とは、derive が書いた、ゲームのコンポーネントの欄1つの名前と旧名と値の記述と範囲の、確かめる前の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct コンポーネントの欄の宣言 {
    名前: &'static str,
    旧名list: Vec<&'static str>, // 属性で書いた順
    値の記述: 欄の値の記述,      // 欄の型が答えた、範囲を持たない記述
    下限: Option<範囲の端の数>,
    上限: Option<範囲の端の数>,
}

impl M不変Data for コンポーネントの欄の宣言 {}
impl MValueObject for コンポーネントの欄の宣言 {}

impl コンポーネントの欄の宣言 {
    /// 欄の名前と、欄の型が答えた値の記述から作る。旧名と範囲は持たない。
    pub fn from名前と値の記述(名前: &'static str, 値の記述: 欄の値の記述) -> Self {
        Self {
            名前,
            旧名list: Vec::new(),
            値の記述,
            下限: None,
            上限: None,
        }
    }

    /// 旧名を1つ足した宣言。
    #[must_use]
    pub fn with旧名(mut self, 旧名: &'static str) -> Self {
        self.旧名list.push(旧名);
        self
    }

    /// 範囲の下限を置き換えた宣言。
    #[must_use]
    pub fn with下限(self, 下限: 範囲の端の数) -> Self {
        Self { 下限: Some(下限), ..self }
    }

    /// 範囲の上限を置き換えた宣言。
    #[must_use]
    pub fn with上限(self, 上限: 範囲の端の数) -> Self {
        Self { 上限: Some(上限), ..self }
    }

    // 欄の記述へ変える。名前か旧名が空か、範囲が値の記述に置けなければ拒む。
    pub(super) fn try_into欄の記述(self) -> Result<欄の記述, 目録に載せる型の宣言の変換Error> {
        let Self {
            名前, 旧名list, 値の記述, 下限, 上限
        } = self;
        let 名前 = 欄の名前::try_from文字列(名前.to_owned())?;
        let mut 名前と旧名 = 欄の名前と旧名::from名前(名前.clone());
        for 旧名 in 旧名list {
            名前と旧名 = 名前と旧名.with旧名(欄の名前::try_from文字列(旧名.to_owned())?);
        }
        let 範囲が合わない = |理由| 目録に載せる型の宣言の変換Error::欄の範囲が合わない { 欄: 名前.clone(), 理由 };
        let 値の記述 = match 下限 {
            Some(下限) => 値の記述.try_with下限(下限).map_err(範囲が合わない)?,
            None => 値の記述,
        };
        let 値の記述 = match 上限 {
            Some(上限) => 値の記述.try_with上限(上限).map_err(範囲が合わない)?,
            None => 値の記述,
        };
        Ok(欄の記述::from名前と旧名と値の記述(名前と旧名, 値の記述))
    }
}
