//! @explain 人物の RPG の会話: 人物定義の区切りの1つ。進行ごとの場面の List を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::会話の場面;

/// @explain @contract 人物のRPGの会話とは、RPG の会話の区切りであり、進行ごとの会話の場面を書いた順に並べた値のことである。0件の場面と、この区切りを書かないことは同じである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 人物のRPGの会話 {
    場面list: Vec<会話の場面>,
}

impl M不変Data for 人物のRPGの会話 {}
impl MValueObject for 人物のRPGの会話 {}

impl 人物のRPGの会話 {
    pub fn new(場面list: Vec<会話の場面>) -> Self {
        Self { 場面list }
    }

    /// @explain 会話の場面の List を取り出す。書いた順である。
    pub fn into場面list(self) -> Vec<会話の場面> {
        self.場面list
    }

    /// @explain 会話の場面の List。書いた順である。
    pub fn 場面list(&self) -> &[会話の場面] {
        &self.場面list
    }
}
