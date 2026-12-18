//! @explain 人物の見出し: 人物定義の区切りの1つ。人物の識別子と名前と作者を持ち、人物定義に必ず要る。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名前, 人物の識別子, 空でない文字列};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 人物の見出し {
    識別子: 人物の識別子,
    名前: 人物の名前,
    作者: Option<空でない文字列>,
}

impl M不変Data for 人物の見出し {}
impl MValueObject for 人物の見出し {}

impl 人物の見出し {
    pub fn new(識別子: 人物の識別子, 名前: 人物の名前) -> Self {
        Self { 識別子, 名前, 作者: None }
    }

    #[must_use]
    pub fn with作者(self, 作者: 空でない文字列) -> Self {
        Self { 作者: Some(作者), ..self }
    }

    #[must_use]
    pub fn with名前(self, 名前: 人物の名前) -> Self {
        Self { 名前, ..self }
    }

    /// @explain 作者の欄を置き換えた見出し。無しを渡すと作者を書かない見出しになる。
    #[must_use]
    pub fn with作者の欄(self, 作者: Option<空でない文字列>) -> Self {
        Self { 作者, ..self }
    }

    #[must_use]
    pub fn with識別子(self, 識別子: 人物の識別子) -> Self {
        Self { 識別子, ..self }
    }

    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    pub fn 名前(&self) -> &人物の名前 {
        &self.名前
    }

    pub fn 作者(&self) -> Option<&空でない文字列> {
        self.作者.as_ref()
    }
}
