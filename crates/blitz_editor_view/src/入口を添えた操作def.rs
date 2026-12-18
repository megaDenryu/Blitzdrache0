//! @explain @purpose @rejected @see 入口を添えた操作: 利用者が求めた1つの画面から求めた操作と、その操作が届いた入口の組。
//! 操作と入口は、画面が積んだときから層6が行い始めるときまで、いつも組で動く。別々に運んで値の等価で結び直すと、同じ操作が2つの入口から届いたときに取り違えるため、1つの値にして運ぶ。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「6.5 お知らせ欄」。

use blitz_design::{MValueObject, M不変Data};

use crate::{利用者の操作の入口, 画面から求めた操作};

/// @proof 入口を添えた操作とは、利用者が求めた1つの画面から求めた操作と、その操作が届いた入口の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 入口を添えた操作 {
    操作: 画面から求めた操作,
    入口: 利用者の操作の入口,
}

impl M不変Data for 入口を添えた操作 {}
impl MValueObject for 入口を添えた操作 {}

impl 入口を添えた操作 {
    pub fn new(操作: 画面から求めた操作, 入口: 利用者の操作の入口) -> Self {
        Self { 操作, 入口 }
    }

    pub fn 操作(&self) -> 画面から求めた操作 {
        self.操作
    }

    pub fn 入口(&self) -> 利用者の操作の入口 {
        self.入口
    }
}
