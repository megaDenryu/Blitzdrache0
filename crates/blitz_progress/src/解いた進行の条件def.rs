//! 解いた進行の条件: 名前を番号へ解いた、会話の場面などが合う進行の条件。

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の指定, 章の番号の範囲, 進行の時点};

/// 解いた進行の条件とは、章の範囲と時間帯の指定を番号で書き、今の進行がその両方に合うかを答える値のことである。既定の値は、どの進行にも合う。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 解いた進行の条件 {
    章: 章の番号の範囲,
    時間帯: 時間帯の指定,
}

impl M不変Data for 解いた進行の条件 {}
impl MValueObject for 解いた進行の条件 {}

impl 解いた進行の条件 {
    /// 章の範囲と時間帯の指定から作る。
    pub fn new(章: 章の番号の範囲, 時間帯: 時間帯の指定) -> Self {
        Self { 章, 時間帯 }
    }

    /// 章の範囲。
    pub fn 章(&self) -> &章の番号の範囲 {
        &self.章
    }

    /// 時間帯の指定。
    pub fn 時間帯(&self) -> &時間帯の指定 {
        &self.時間帯
    }

    /// 進行の時点が条件に合うか。
    pub fn 合うか(&self, 時点: &進行の時点) -> bool {
        self.章.含むか(時点.章()) && self.時間帯.合うか(時点.時間帯())
    }
}
