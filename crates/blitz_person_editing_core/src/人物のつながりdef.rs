//! @explain 人物のつながり: 人物定義の区切りの1つ。ほかの人物への片方向のつながりの List を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::つながりの相手;

/// @explain @contract 人物のつながりとは、人物からほかの人物への片方向のつながりを、書いた順に並べた、人物定義の区切りのことである。0件のつながりと、つながりの区切りを書かないことは同じである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 人物のつながり {
    相手list: Vec<つながりの相手>,
}

impl M不変Data for 人物のつながり {}
impl MValueObject for 人物のつながり {}

impl 人物のつながり {
    pub fn new(相手list: Vec<つながりの相手>) -> Self {
        Self { 相手list }
    }

    /// @explain つながりの相手の List を取り出す。書いた順である。
    pub fn into相手list(self) -> Vec<つながりの相手> {
        self.相手list
    }

    /// @explain つながりの相手の List。書いた順である。
    pub fn 相手list(&self) -> &[つながりの相手] {
        &self.相手list
    }
}
