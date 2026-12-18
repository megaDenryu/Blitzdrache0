//! @explain 会話の場面: 場面の条件ごとの、人物の居場所と様子と会話。

use blitz_design::{MValueObject, M不変Data};

use crate::{会話, 場所の名前, 場面の条件, 空でない文字列};

/// @explain @contract @coupled 会話の場面とは、ある場面の条件が合うときの、人物の居場所と様子と会話を持つ値のことである。会話は必ず持ち、行が0件でもよい。
/// 同じ進行の時点に2つ以上の場面の条件が当てはまったときは、ファイルの中で後に書いた場面が優先される。この約束は、進行に当てはまる場面を選ぶ関数(`blitz_rpg_conversation` の `会話の場面の判定::from場面list`)が使い、この値は書いた順を保つだけである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 会話の場面 {
    条件: 場面の条件,
    居場所: Option<場所の名前>,
    様子: Option<空でない文字列>,
    会話: 会話,
    もう一度話すときの会話: Option<会話>,
}

impl M不変Data for 会話の場面 {}
impl MValueObject for 会話の場面 {}

impl 会話の場面 {
    /// @explain 会話から作る。条件は持たず(どの進行にも合う)、居場所も様子も2回目の会話も持たない。
    pub fn new(会話: 会話) -> Self {
        Self {
            条件: 場面の条件::default(),
            居場所: None,
            様子: None,
            会話,
            もう一度話すときの会話: None,
        }
    }

    #[must_use]
    pub fn with条件(self, 条件: 場面の条件) -> Self {
        Self { 条件, ..self }
    }

    #[must_use]
    pub fn with居場所(self, 居場所: 場所の名前) -> Self {
        Self { 居場所: Some(居場所), ..self }
    }

    #[must_use]
    pub fn with様子(self, 様子: 空でない文字列) -> Self {
        Self { 様子: Some(様子), ..self }
    }

    #[must_use]
    pub fn withもう一度話すときの会話(self, もう一度話すときの会話: 会話) -> Self {
        Self {
            もう一度話すときの会話: Some(もう一度話すときの会話),
            ..self
        }
    }

    /// @explain 居場所の欄を置き換えた場面。無しを渡すと居場所を書かない場面になる。
    #[must_use]
    pub fn with居場所の欄(self, 居場所: Option<場所の名前>) -> Self {
        Self { 居場所, ..self }
    }

    /// @explain 様子の欄を置き換えた場面。無しを渡すと様子を書かない場面になる。
    #[must_use]
    pub fn with様子の欄(self, 様子: Option<空でない文字列>) -> Self {
        Self { 様子, ..self }
    }

    #[must_use]
    pub fn with会話(self, 会話: 会話) -> Self {
        Self { 会話, ..self }
    }

    /// @explain 2回目の会話の欄を置き換えた場面。無しを渡すと2回目の会話を書かない場面になる。
    #[must_use]
    pub fn withもう一度話すときの会話の欄(self, もう一度話すときの会話: Option<会話>) -> Self {
        Self { もう一度話すときの会話, ..self }
    }

    /// @explain @coupled 話す順に会話を並べる。会話、続けて行のある2回目の会話である。2回目の会話を省いたときと、空の配列で書いたときは、会話だけを並べる。話した回数から会話を選ぶ規則(`blitz_rpg_conversation` の `話した回数::会話を選ぶ`)へ渡す。
    pub fn iter話す順の会話(&self) -> impl Iterator<Item = &会話> {
        std::iter::once(&self.会話).chain(self.もう一度話すときの会話.as_ref().filter(|会話| !会話.行list().is_empty()))
    }

    /// @explain 場面の条件(章と時間帯を名前で書いたもの)。
    pub fn 条件(&self) -> &場面の条件 {
        &self.条件
    }

    /// @explain 居場所。書いていなければ無い。
    pub fn 居場所(&self) -> Option<&場所の名前> {
        self.居場所.as_ref()
    }

    /// @explain 様子。書いていなければ無い。
    pub fn 様子(&self) -> Option<&空でない文字列> {
        self.様子.as_ref()
    }

    pub fn 会話(&self) -> &会話 {
        &self.会話
    }

    /// @explain 2回目の会話。書いていなければ無い。
    pub fn もう一度話すときの会話(&self) -> Option<&会話> {
        self.もう一度話すときの会話.as_ref()
    }
}
