//! @explain 物語帳の登場人物。台詞の話者として指される。

use crate::{登場人物名, 登場人物識別子};
use blitz_design::{MEntity, M不変Data, M不変Entity};

/// @explain @coupled 登場人物とは、物語帳に登録された話し手のことである。台詞は識別子で指すため、名前を変えると全部の台詞の話者の表示が変わる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 登場人物 {
    識別子: 登場人物識別子,
    名前: 登場人物名,
}

impl M不変Data for 登場人物 {}
impl M不変Entity for 登場人物 {}
impl MEntity for 登場人物 {
    type 識別子 = 登場人物識別子;

    fn 識別子(&self) -> &登場人物識別子 {
        &self.識別子
    }
}

impl 登場人物 {
    /// @explain @coupled 識別子と名前から登場人物を作る。識別子が帳の中で重ならないことは物語帳が確認する。
    pub fn new(識別子: 登場人物識別子, 名前: 登場人物名) -> Self {
        Self { 識別子, 名前 }
    }

    pub fn 識別子(&self) -> &登場人物識別子 {
        &self.識別子
    }

    pub fn 名前(&self) -> &登場人物名 {
        &self.名前
    }
}
