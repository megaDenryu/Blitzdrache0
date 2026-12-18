//! @explain 人物の台本: 1人の人物の識別子と、その人物の会話の場面のList。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の識別子, 台本の場面};

/// @explain @purpose 人物の台本とは、1人の人物の識別子と、その人物の会話の場面のList(書いた順)の組のことである。台本を作るときに、人物の識別子と場面のListの組を、位置で区別するタプルでなく名前の付いた値で渡す。
#[derive(Debug, Clone, PartialEq)]
pub struct 人物の台本 {
    識別子: 人物の識別子,
    場面list: Vec<台本の場面>,
}

impl M不変Data for 人物の台本 {}
impl MValueObject for 人物の台本 {}

impl 人物の台本 {
    /// @explain 人物の識別子と、書いた順の場面のListから作る。場面が無い人物は空のListを渡す。
    pub fn new(識別子: 人物の識別子, 場面list: Vec<台本の場面>) -> Self {
        Self { 識別子, 場面list }
    }

    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// @explain 場面のList(書いた順)。
    pub fn 場面list(&self) -> &[台本の場面] {
        &self.場面list
    }

    pub fn into識別子と場面list(self) -> (人物の識別子, Vec<台本の場面>) {
        (self.識別子, self.場面list)
    }
}
