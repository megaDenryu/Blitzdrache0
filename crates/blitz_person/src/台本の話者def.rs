//! @explain 台本の話者: ベイクした会話の1行を話す人の表示名。

use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose 台本の話者とは、ベイクした会話の1行を話す人の表示名のことである。台詞の行の文と取り違えないために、文とは別の型にする。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 台本の話者 {
    文字列: String,
}

impl M不変Data for 台本の話者 {}
impl MValueObject for 台本の話者 {}

impl 台本の話者 {
    /// @contract 表示名から作る。人物定義を読み込むときに空でないと確認済みの値を渡す。
    pub fn new(文字列: String) -> Self {
        Self { 文字列 }
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
