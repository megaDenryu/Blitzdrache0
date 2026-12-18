//! @explain 話した回数: 人物に話しかけた回数と、その回数で出す会話を選ぶ規則。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract @purpose 話した回数とは、人物に話しかけた回数を1から数えた値のことである。1回目から始まり、0回目は作れない。次の回数は1つ増え、上限で止まる。
/// 会話を選ぶ規則は、場面の形を知らない。呼び出し側が話す順に並べた会話を渡し、n 回目(1から数える)の会話があればそれを、無ければ最後の会話を選ぶ。回数を数えることと、場面が変わったら1回目に戻すことは、ゲームの状態であり、この値は持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 話した回数 {
    回数: usize,
}

impl M不変Data for 話した回数 {}
impl MValueObject for 話した回数 {}

impl Default for 話した回数 {
    fn default() -> Self {
        Self::new()
    }
}

impl 話した回数 {
    /// @explain 1回目を表す話した回数を作る。
    pub fn new() -> Self {
        Self { 回数: 1 }
    }

    /// @explain 次の回数。上限に達していれば同じ回数を返す。
    #[must_use]
    pub fn 次の回数(&self) -> Self {
        Self { 回数: self.回数.saturating_add(1) }
    }

    /// @explain 話す順に並べた会話から、この回数の会話を選ぶ。n 回目の会話があればそれを、無ければ最後の会話を返す。会話が1つも無いときだけ None を返す。
    pub fn 会話を選ぶ<会話>(&self, 話す順の会話: impl IntoIterator<Item = 会話>) -> Option<会話> {
        let mut 選んだ会話 = None;
        for (位置, 会話) in 話す順の会話.into_iter().enumerate() {
            選んだ会話 = Some(会話);
            if 位置.saturating_add(1) >= self.回数 {
                break;
            }
        }
        選んだ会話
    }
}
