//! @explain 時点ごとの場面の番号: 進行の時点1つについて、判定が選んだ場面の番号と、合った場面の番号の全部。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の時点;

use crate::{場面の番号, 時点ごとの判定};

/// @explain @contract 時点ごとの場面の番号とは、進行の定義の章と時間帯の組1つについて、その時点で判定が選んだ場面の番号(無ければ無い)と、その時点に合った場面の番号の全部(昇順)を持つ値のことである。
/// 判定が選んだ場面は、合った場面のうち最後の場面である。選んだ場面の会話が空で話しかけられなくても、選んだ場面として持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 時点ごとの場面の番号 {
    時点: 進行の時点,
    選ばれる場面: Option<場面の番号>,
    合う場面list: Vec<場面の番号>,
}

impl M不変Data for 時点ごとの場面の番号 {}
impl MValueObject for 時点ごとの場面の番号 {}

impl 時点ごとの場面の番号 {
    // @explain @coupled フォルダーを読む経路と同じ時点ごとの判定から、番号だけを取り出す。
    pub(super) fn from時点ごとの判定(判定: &時点ごとの判定<'_>) -> Self {
        Self {
            時点: 判定.時点().時点(),
            選ばれる場面: 判定.場面の判定().当たった場面().map(|場面| 場面.場面の番号()),
            合う場面list: 判定.合う場面list().iter().map(|場面| 場面.場面の番号()).collect(),
        }
    }

    pub fn 時点(&self) -> 進行の時点 {
        self.時点
    }

    pub fn 選ばれる場面(&self) -> Option<場面の番号> {
        self.選ばれる場面
    }

    /// @explain その時点に合った場面の番号の全部。昇順であり、選ばれる場面はその最後である。
    pub fn 合う場面list(&self) -> &[場面の番号] {
        &self.合う場面list
    }
}
