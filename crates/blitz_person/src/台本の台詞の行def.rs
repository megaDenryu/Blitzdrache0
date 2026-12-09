//! 台本の台詞の行: ベイクした会話の1行。台詞の識別子と話者と文を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::声の素材の識別子;
use blitz_rpg_conversation::台詞の識別子;

use crate::台本の話者;

/// 台本の台詞の行とは、ベイクした会話の1行の、台詞の識別子と話者と文の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 台本の台詞の行 {
    台詞の識別子: 台詞の識別子,
    話者: 台本の話者,
    文: String,
}

impl M不変Data for 台本の台詞の行 {}
impl MValueObject for 台本の台詞の行 {}

impl 台本の台詞の行 {
    /// 台詞の識別子と話者と文から作る。台詞の識別子は、ベイクする側が人物定義の核の導き方で導いた値である。
    pub fn new(台詞の識別子: 台詞の識別子, 話者: 台本の話者, 文: String) -> Self {
        Self { 台詞の識別子, 話者, 文 }
    }

    /// 台詞の識別子。
    pub fn 台詞の識別子(&self) -> 台詞の識別子 {
        self.台詞の識別子
    }

    /// 話者。
    pub fn 話者(&self) -> &str {
        self.話者.文字列()
    }

    /// 文。
    pub fn 文(&self) -> &str {
        &self.文
    }

    /// この行の声の素材の識別子。台詞の識別子の64ビットの値をそのまま使う。
    pub fn to声の素材の識別子(&self) -> 声の素材の識別子 {
        声の素材の識別子::from値(self.台詞の識別子.値())
    }
}
