//! @explain @purpose 欄の名前と旧名の宣言: derive が書く、欄1つの名前と旧名の文字列。ゲームのコンポーネントの欄の宣言と、ゲームの物の型の欄の宣言が持ち、記述の側の `欄の名前と旧名` へ変える所をここ1か所にする。

use blitz_design::{MValueObject, M不変Data};

use crate::{欄の名前, 欄の名前と旧名, 空でない文字列の生成Error};

// @proof 欄の名前と旧名の宣言とは、derive が書いた、欄1つの名前と、旧名の属性で書いた前の名前の列の、検査する前の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 欄の名前と旧名の宣言 {
    名前: &'static str,
    旧名list: Vec<&'static str>, // 属性で書いた順
}

impl M不変Data for 欄の名前と旧名の宣言 {}
impl MValueObject for 欄の名前と旧名の宣言 {}

impl 欄の名前と旧名の宣言 {
    // @explain 欄の名前から作る。旧名は持たない。
    pub(crate) fn from名前(名前: &'static str) -> Self {
        Self { 名前, 旧名list: Vec::new() }
    }

    // @explain 旧名を1つ足した宣言。
    #[must_use]
    pub(crate) fn with旧名(mut self, 旧名: &'static str) -> Self {
        self.旧名list.push(旧名);
        self
    }

    // @explain @contract 記述の側の欄の名前と旧名へ変換する。名前か旧名が空ならエラーを返す。
    pub(crate) fn try_into欄の名前と旧名(self) -> Result<欄の名前と旧名, 空でない文字列の生成Error> {
        let Self { 名前, 旧名list } = self;
        let mut 名前と旧名 = 欄の名前と旧名::from名前(欄の名前::try_from文字列(名前.to_owned())?);
        for 旧名 in 旧名list {
            名前と旧名 = 名前と旧名.with旧名(欄の名前::try_from文字列(旧名.to_owned())?);
        }
        Ok(名前と旧名)
    }
}
