//! @explain 見せる物の中の、名前と値と書き換えられるかの組。

#[path = "見せる欄def/見せる欄の値def.rs"]
mod 見せる欄の値def;
#[path = "見せる欄def/見せる欄の名前def.rs"]
mod 見せる欄の名前def;
#[path = "見せる欄def/見せる欄の指し先def.rs"]
mod 見せる欄の指し先def;
#[path = "見せる欄def/見せる欄の書き換えの可否kind.rs"]
mod 見せる欄の書き換えの可否kind;

pub use 見せる欄の値def::{見せる欄の値, 見せる番号, 見せる選択肢, 見せる選択肢の生成Error};
pub use 見せる欄の名前def::見せる欄の名前;
pub use 見せる欄の指し先def::見せる欄の指し先;
pub use 見せる欄の書き換えの可否kind::見せる欄の書き換えの可否Kind;

#[derive(Debug, Clone, PartialEq)]
pub struct 見せる欄 {
    名前: 見せる欄の名前,
    値: 見せる欄の値,
    書き換えの可否: 見せる欄の書き換えの可否Kind,
}

impl blitz_design::M不変Data for 見せる欄 {}

impl 見せる欄 {
    pub fn from名前と値と書き換えの可否(名前: 見せる欄の名前, 値: 見せる欄の値, 書き換えの可否: 見せる欄の書き換えの可否Kind) -> Self {
        Self { 名前, 値, 書き換えの可否 }
    }

    pub fn 名前(&self) -> &見せる欄の名前 {
        &self.名前
    }

    pub fn 値(&self) -> &見せる欄の値 {
        &self.値
    }

    pub fn 書き換えの可否(&self) -> 見せる欄の書き換えの可否Kind {
        self.書き換えの可否
    }
}
