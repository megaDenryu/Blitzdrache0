//! 声つきの会話の行: 会話の行1つと、その行の声の有無の組。

use blitz_design::{MValueObject, M不変Data};

use super::声の有無kind::声の有無Kind;
use crate::会話の行;

/// 声つきの会話の行とは、会話の行1つと、その行の台詞の声のファイルの有無の組のことである。行と声の有無を別々の List で持つと、数がずれて行が黙って落ちるので、1つの値にして組で持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 声つきの会話の行 {
    行: 会話の行,
    声: 声の有無Kind,
}

impl M不変Data for 声つきの会話の行 {}
impl MValueObject for 声つきの会話の行 {}

impl 声つきの会話の行 {
    pub(super) fn new(行: 会話の行, 声: 声の有無Kind) -> Self {
        Self { 行, 声 }
    }

    /// 会話の行。
    pub fn 行(&self) -> &会話の行 {
        &self.行
    }

    /// その行の台詞の声の有無。
    pub fn 声(&self) -> 声の有無Kind {
        self.声
    }
}
