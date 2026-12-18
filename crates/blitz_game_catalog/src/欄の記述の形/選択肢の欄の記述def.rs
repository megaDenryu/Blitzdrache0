//! @contract @explain 選択肢の欄の記述: 選択肢の欄の、既定値と選べる名前の列。選べる名前は重ならず、既定値は選べる名前のどれかである。

#[path = "選択肢の欄の記述def/選択肢の欄の記述の素データdef.rs"]
mod 選択肢の欄の記述の素データdef;

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{選択肢の名前, 選択肢の欄の記述の生成Error};
pub(crate) use 選択肢の欄の記述の素データdef::選択肢の欄の記述の素データ;

/// @explain 選択肢の欄の記述とは、選択肢の欄1つの既定値と、選べる名前を宣言した順に並べた列の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 選択肢の欄の記述 {
    既定値: 選択肢の名前,
    選べる名前list: Vec<選択肢の名前>,
}

impl M不変Data for 選択肢の欄の記述 {}
impl MValueObject for 選択肢の欄の記述 {}

impl 選択肢の欄の記述 {
    /// @explain @contract 既定値と選べる名前の列から作る。選べる名前が重なるか、既定値が選べる名前に無ければエラーを返す。選べる名前が空なら、既定値が無いとしてエラーを返す。
    pub fn try_from既定値と選べる名前list(既定値: 選択肢の名前, 選べる名前list: Vec<選択肢の名前>) -> Result<Self, 選択肢の欄の記述の生成Error> {
        let mut 見た名前set = BTreeSet::new();
        for 名前 in &選べる名前list {
            if !見た名前set.insert(名前) {
                return Err(選択肢の欄の記述の生成Error::選べる名前が重なる(名前.clone()));
            }
        }
        if !見た名前set.contains(&既定値) {
            return Err(選択肢の欄の記述の生成Error::既定値が選べる名前に無い(既定値));
        }
        Ok(Self { 既定値, 選べる名前list })
    }

    pub fn 既定値(&self) -> &選択肢の名前 {
        &self.既定値
    }

    /// @explain 選べる名前を、宣言した順に並べた列。
    pub fn 選べる名前list(&self) -> &[選択肢の名前] {
        &self.選べる名前list
    }

    pub fn 選べる名前にあるか(&self, 名前: &選択肢の名前) -> bool {
        self.選べる名前list.contains(名前)
    }
}
