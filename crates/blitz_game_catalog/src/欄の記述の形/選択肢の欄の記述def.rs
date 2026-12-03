//! 選択肢の欄の記述: 選択肢の欄の、既定値と選べる名前の列。選べる名前は重ならず、既定値は選べる名前のどれかである。

#[path = "選択肢の欄の記述def/選択肢の欄の記述の素データdef.rs"]
mod 選択肢の欄の記述の素データdef;

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{選択肢の名前, 選択肢の欄の記述の生成Error};
pub(crate) use 選択肢の欄の記述の素データdef::選択肢の欄の記述の素データ;

/// 選択肢の欄の記述とは、選択肢の欄1つの既定値と、選べる名前を宣言した順に並べた列の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 選択肢の欄の記述 {
    既定値: 選択肢の名前,
    選べる名前list: Vec<選択肢の名前>,
}

impl M不変Data for 選択肢の欄の記述 {}
impl MValueObject for 選択肢の欄の記述 {}

impl 選択肢の欄の記述 {
    /// 既定値と選べる名前の列から作る。選べる名前が重なるか、既定値が選べる名前に無ければ拒む。選べる名前が空なら、既定値が無いとして拒む。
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

    /// 選択肢の derive が enum の選択肢から書いた、既定値と選べる名前の列から作る。derive は、名前が空でないことと、名前が重ならないことと、既定値が選べる名前にあることを確かめてから書くので、拒まれたらバグである。
    pub fn from選択肢の宣言(既定値: &'static str, 選べる名前list: &'static [&'static str]) -> Self {
        let 名前にする = |名前: &str| 選択肢の名前::try_from文字列(名前.to_owned()).unwrap_or_else(|理由| panic!("選択肢の derive は空の名前を書かない(書いたのはバグである): {理由}"));
        Self::try_from既定値と選べる名前list(名前にする(既定値), 選べる名前list.iter().map(|名前| 名前にする(*名前)).collect())
            .unwrap_or_else(|理由| panic!("選択肢の derive は重なる名前と選べる名前に無い既定値を書かない(書いたのはバグである): {理由}"))
    }

    /// 既定値。
    pub fn 既定値(&self) -> &選択肢の名前 {
        &self.既定値
    }

    /// 選べる名前を、宣言した順に並べた列。
    pub fn 選べる名前list(&self) -> &[選択肢の名前] {
        &self.選べる名前list
    }

    /// 名前が、選べる名前のどれかか。
    pub fn 選べる名前にあるか(&self, 名前: &選択肢の名前) -> bool {
        self.選べる名前list.contains(名前)
    }
}
