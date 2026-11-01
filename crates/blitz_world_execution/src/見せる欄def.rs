//! 見せる物の中の、名前と値と書き換えられるかの組。

#[path = "見せる欄def/見せる欄の値def.rs"]
mod 見せる欄の値def;
#[path = "見せる欄def/見せる欄の名前def.rs"]
mod 見せる欄の名前def;
#[path = "見せる欄def/見せる欄の指し先def.rs"]
mod 見せる欄の指し先def;
#[path = "見せる欄def/見せる欄の書き換えの可否kinddef.rs"]
mod 見せる欄の書き換えの可否kinddef;

pub use 見せる欄の値def::{見せる欄の値, 見せる番号, 見せる選択肢, 見せる選択肢の生成Error};
pub use 見せる欄の名前def::見せる欄の名前;
pub use 見せる欄の指し先def::見せる欄の指し先;
pub use 見せる欄の書き換えの可否kinddef::見せる欄の書き換えの可否Kind;

/// 名前と今の値と、書き換えられるかを持つ、見せる欄1つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 見せる欄 {
    名前: 見せる欄の名前,
    値: 見せる欄の値,
    書き換えの可否: 見せる欄の書き換えの可否Kind,
}

impl blitz_design::M不変Data for 見せる欄 {}

impl 見せる欄 {
    /// 名前と今の値と書き換えの可否から見せる欄を作る。
    pub fn from名前と値と書き換えの可否(名前: 見せる欄の名前, 値: 見せる欄の値, 書き換えの可否: 見せる欄の書き換えの可否Kind) -> Self {
        Self { 名前, 値, 書き換えの可否 }
    }

    /// 欄の名前を貸す。
    pub fn 名前(&self) -> &見せる欄の名前 {
        &self.名前
    }

    /// ゲームが答えた時点の値を貸す。
    pub fn 値(&self) -> &見せる欄の値 {
        &self.値
    }

    /// 利用者が書き換えられる欄かを返す。
    pub fn 書き換えの可否(&self) -> 見せる欄の書き換えの可否Kind {
        self.書き換えの可否
    }
}
