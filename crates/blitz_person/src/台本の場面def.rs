//! 台本の場面: 人物定義の会話の場面1つを、進行の定義の番号へ解いて写したもの。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の条件;
use blitz_rpg_conversation::会話の場面の判定対象;

use crate::台本の台詞の行;

/// 台本の場面とは、人物定義の会話の場面1つを、進行の定義の番号へ解いて写したもののことである。
/// 居場所と様子は、書いていなければ無い。2回目の会話は、空なら無いものとして扱う。
#[derive(Debug, Clone, PartialEq)]
pub struct 台本の場面 {
    進行の条件: 進行の条件,
    居場所: Option<String>,
    様子: Option<String>,
    会話: Vec<台本の台詞の行>,
    二回目の会話: Vec<台本の台詞の行>, // 空なら2回目の会話は無い
}

impl M不変Data for 台本の場面 {}
impl MValueObject for 台本の場面 {}

impl 台本の場面 {
    /// 進行の条件・居場所・様子・会話・2回目の会話から作る。2回目の会話が無い場面は、空の並びを渡す。
    pub fn new(進行の条件: 進行の条件, 居場所: Option<String>, 様子: Option<String>, 会話: Vec<台本の台詞の行>, 二回目の会話: Vec<台本の台詞の行>) -> Self {
        Self { 進行の条件, 居場所, 様子, 会話, 二回目の会話 }
    }

    /// 居場所。書いていなければ無い。
    pub fn 居場所(&self) -> Option<&str> {
        self.居場所.as_deref()
    }

    /// 様子。書いていなければ無い。
    pub fn 様子(&self) -> Option<&str> {
        self.様子.as_deref()
    }

    /// 話す順の会話。会話、続けて2回目の会話が空でなければ2回目の会話。人物定義の核の `会話の場面::iter話す順の会話` と同じ規則である。
    pub fn iter話す順の会話(&self) -> impl Iterator<Item = &[台本の台詞の行]> {
        std::iter::once(self.会話.as_slice()).chain(Some(self.二回目の会話.as_slice()).filter(|会話| !会話.is_empty()))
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
