//! 会話: 場面で人物と話し手が交わす、会話の行の並び。

use blitz_design::{MValueObject, M不変Data};

use crate::会話の行;

/// 会話とは、会話の行を書いた順に並べた値のことである。行が0件の会話は、様子だけを見せて話しかけられない場面を表す。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 会話 {
    行list: Vec<会話の行>,
}

impl M不変Data for 会話 {}
impl MValueObject for 会話 {}

impl 会話 {
    /// 会話の行の並びから作る。
    pub fn new(行list: Vec<会話の行>) -> Self {
        Self { 行list }
    }

    /// 会話の行の並び。書いた順である。
    pub fn 行list(&self) -> &[会話の行] {
        &self.行list
    }
}
