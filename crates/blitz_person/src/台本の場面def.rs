//! 台本の場面: 人物定義の会話の場面1つを、進行の定義の番号へ解いて変換したもの。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の条件;
use blitz_rpg_conversation::会話の場面の判定対象;

use crate::台本の台詞の行;

/// 台本の場面とは、人物定義の会話の場面1つを、進行の定義の番号へ解いて変換したもののことである。
/// 居場所と様子と2回目の会話は、書いていなければ無い。
#[derive(Debug, Clone, PartialEq)]
pub struct 台本の場面 {
    進行の条件: 進行の条件,
    居場所: Option<String>,
    様子: Option<String>,
    会話: Vec<台本の台詞の行>,
    二回目の会話: Option<Vec<台本の台詞の行>>,
}

impl M不変Data for 台本の場面 {}
impl MValueObject for 台本の場面 {}

impl 台本の場面 {
    /// 進行の条件と会話から作る。居場所・様子・2回目の会話は無い場面になり、`with〜` で置き換える。
    pub fn new(進行の条件: 進行の条件, 会話: Vec<台本の台詞の行>) -> Self {
        Self {
            進行の条件,
            居場所: None,
            様子: None,
            会話,
            二回目の会話: None,
        }
    }

    /// 居場所を置き換えた場面。
    #[must_use]
    pub fn with居場所(self, 居場所: String) -> Self {
        Self { 居場所: Some(居場所), ..self }
    }

    /// 様子を置き換えた場面。
    #[must_use]
    pub fn with様子(self, 様子: String) -> Self {
        Self { 様子: Some(様子), ..self }
    }

    /// 2回目の会話を置き換えた場面。
    #[must_use]
    pub fn with二回目の会話(self, 二回目の会話: Vec<台本の台詞の行>) -> Self {
        Self {
            二回目の会話: Some(二回目の会話), ..self
        }
    }

    /// 居場所。書いていなければ無い。
    pub fn 居場所(&self) -> Option<&str> {
        self.居場所.as_deref()
    }

    /// 様子。書いていなければ無い。
    pub fn 様子(&self) -> Option<&str> {
        self.様子.as_deref()
    }

    /// 話す順の会話。1回目の会話に続けて、行があるときだけ2回目の会話を返す。人物定義の核の `会話の場面::iter話す順の会話` と同じ規則である。
    pub fn iter話す順の会話(&self) -> impl Iterator<Item = &[台本の台詞の行]> {
        std::iter::once(self.会話.as_slice()).chain(self.二回目の会話.as_deref().filter(|会話| !会話.is_empty()))
    }
}

impl 会話の場面の判定対象 for 台本の場面 {
    fn 進行の条件(&self) -> &進行の条件 {
        &self.進行の条件
    }

    fn 会話が空か(&self) -> bool {
        self.会話.is_empty()
    }
}
