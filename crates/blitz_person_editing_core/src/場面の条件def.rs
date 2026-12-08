//! 場面の条件: 会話の場面が合う進行(章と時間帯)の指定。

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の名前, 章の範囲};

/// 場面の条件とは、会話の場面が合う章の範囲と時間帯の並びを持つ値のことである。省いた指定は、どの章・どの時間帯にも合う。進行にこの条件が合うかを判断するのは工程3であり、この値は形だけを持つ。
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

    /// 時間帯の並びを置き換えた条件。空の並びは、どの時間帯にも合うことを表す。
    #[must_use]
    pub fn with時間帯list(self, 時間帯list: Vec<時間帯の名前>) -> Self {
        Self { 時間帯list, ..self }
    }

    /// 章の範囲。
    pub fn 章(&self) -> &章の範囲 {
        &self.章
    }

    /// 時間帯の並び。空ならどの時間帯にも合う。
    pub fn 時間帯list(&self) -> &[時間帯の名前] {
        &self.時間帯list
    }
}
