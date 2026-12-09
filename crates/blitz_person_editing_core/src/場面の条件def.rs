//! 場面の条件: 会話の場面が合う進行(章と時間帯)の指定。

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の名前, 章の範囲};

/// 場面の条件とは、会話の場面を有効にする章の範囲と時間帯の List を持つ値のことである。指定を省いた項目は、どの章・どの時間帯でも条件を満たすものとして扱う。現在の進行がこの条件を満たすかの判定は大河 #496 の工程3 で行い、この値は条件のデータだけを持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 場面の条件 {
    章: 章の範囲,
    時間帯list: Vec<時間帯の名前>,
}

impl M不変Data for 場面の条件 {}
impl MValueObject for 場面の条件 {}

impl 場面の条件 {
    /// 章の範囲を置き換えた条件。
    #[must_use]
    pub fn with章(self, 章: 章の範囲) -> Self {
        Self { 章, ..self }
    }

    /// 時間帯の List を置き換えた場面の条件。空の List は、どの時間帯でも条件を満たすことを表す。
    #[must_use]
    pub fn with時間帯list(self, 時間帯list: Vec<時間帯の名前>) -> Self {
        Self { 時間帯list, ..self }
    }

    /// 章の範囲。
    pub fn 章(&self) -> &章の範囲 {
        &self.章
    }

    /// 時間帯の List。空ならどの時間帯でも条件を満たす。
    pub fn 時間帯list(&self) -> &[時間帯の名前] {
        &self.時間帯list
    }
}
