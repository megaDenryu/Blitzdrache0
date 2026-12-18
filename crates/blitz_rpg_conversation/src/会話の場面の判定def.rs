//! @explain 会話の場面の判定: 今の進行で、どの場面が当たり、話しかけられるか。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の時点;

use crate::会話の場面の判定対象;

/// @explain 会話の場面の判定とは、書いた順に並べた場面のうち、今の進行に合う最後の場面を選んだ結果のことである。どの場面にも合わなければ、当たる場面が無い。当たった場面の会話が空なら、当たったが話しかけられない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 会話の場面の判定<場面> {
    /// @explain 今の進行に合う場面が1つも無い。話しかけられない。
    当たる場面が無い,
    /// @explain 場面に当たったが、その会話が空である。話しかけられない。
    当たったが話しかけられない(場面),
    /// @explain 場面に当たり、その会話に行がある。話しかけられる。
    話しかけられる(場面),
}

impl<場面: M不変Data> M不変Data for 会話の場面の判定<場面> {}
impl<場面: MValueObject> MValueObject for 会話の場面の判定<場面> {}

impl<場面: 会話の場面の判定対象> 会話の場面の判定<場面> {
    /// @explain @contract 書いた順の場面の List から、今の進行に合う最後の場面を選ぶ。同じ進行に2つ以上の場面が合ったときは、後に書いた場面が優先される。
    pub fn from場面list(時点: &進行の時点, 場面list: impl IntoIterator<Item = 場面>) -> Self {
        match 場面list.into_iter().filter(|場面| 場面.進行の条件().合うか(時点)).last() {
            None => Self::当たる場面が無い,
            Some(場面) if 場面.会話が空か() => Self::当たったが話しかけられない(場面),
            Some(場面) => Self::話しかけられる(場面),
        }
    }
}

impl<場面> 会話の場面の判定<場面> {
    pub fn 話しかけられるか(&self) -> bool {
        matches!(self, Self::話しかけられる(_))
    }

    /// @explain 当たった場面。当たる場面が無ければ None を返す。
    pub fn 当たった場面(&self) -> Option<&場面> {
        match self {
            Self::当たる場面が無い => None,
            Self::当たったが話しかけられない(場面) | Self::話しかけられる(場面) => Some(場面),
        }
    }
}
