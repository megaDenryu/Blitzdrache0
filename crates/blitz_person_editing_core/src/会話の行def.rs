//! 会話の行: 会話の1行。話者と文の組。

use blitz_design::{MValueObject, M不変Data};

use crate::空でない文字列;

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
}
