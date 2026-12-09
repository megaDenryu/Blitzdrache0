//! 会話の行: 会話の1行。話者と文の組。

use blitz_design::{MValueObject, M不変Data};

use blitz_rpg_conversation::台詞の識別子;

use crate::{人物の識別子, 台詞の識別子の畳み込み, 空でない文字列};

/// 会話の行とは、会話の中の1行であり、話者の名前と台詞の文の組のことである。どちらも空でない文字列である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 会話の行 {
    話者: 空でない文字列,
    文: 空でない文字列,
}

impl M不変Data for 会話の行 {}
impl MValueObject for 会話の行 {}

impl 会話の行 {
    /// 話者と文から作る。
    pub fn new(話者: 空でない文字列, 文: 空でない文字列) -> Self {
        Self { 話者, 文 }
    }

    /// 話者の名前。
    pub fn 話者(&self) -> &空でない文字列 {
        &self.話者
    }

    /// 台詞の文。
    pub fn 文(&self) -> &空でない文字列 {
        &self.文
    }

    /// この行の台詞の識別子。人物の識別子・話者・文から導き、行の位置を使わない。
    pub fn to台詞の識別子(&self, 人物: &人物の識別子) -> 台詞の識別子 {
        台詞の識別子の畳み込み::new()
            .文字列を足す(人物.文字列())
            .文字列を足す(self.話者.文字列())
            .文字列を足す(self.文.文字列())
            .to台詞の識別子()
    }
}
