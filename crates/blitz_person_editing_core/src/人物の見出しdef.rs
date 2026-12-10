//! 人物の見出し: 人物定義の区切りの1つ。人物の識別子と名前と作者を持ち、人物定義に必ず要る。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名前, 人物の識別子, 空でない文字列};

/// 人物の見出しとは、人物を指す識別子と、ゲームで見せる名前と、省いてよい作者を持つ、人物定義の区切りのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 人物の見出し {
    識別子: 人物の識別子,
    名前: 人物の名前,
    作者: Option<空でない文字列>,
}

impl M不変Data for 人物の見出し {}
impl MValueObject for 人物の見出し {}

impl 人物の見出し {
    /// 識別子と名前から作る。作者は持たない。
    pub fn new(識別子: 人物の識別子, 名前: 人物の名前) -> Self {
        Self { 識別子, 名前, 作者: None }
    }

    /// 作者を置き換えた見出し。
    #[must_use]
    pub fn with作者(self, 作者: 空でない文字列) -> Self {
        Self { 作者: Some(作者), ..self }
    }

    /// 名前を置き換えた見出し。
    #[must_use]
    pub fn with名前(self, 名前: 人物の名前) -> Self {
        Self { 名前, ..self }
    }

    /// 作者の欄を置き換えた見出し。無しを渡すと作者を書かない見出しになる。
    #[must_use]
    pub fn with作者の欄(self, 作者: Option<空でない文字列>) -> Self {
        Self { 作者, ..self }
    }

    /// 識別子を置き換えた見出し。
    #[must_use]
    pub fn with識別子(self, 識別子: 人物の識別子) -> Self {
        Self { 識別子, ..self }
    }

    /// 人物の識別子。
    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// 人物の名前。
    pub fn 名前(&self) -> &人物の名前 {
        &self.名前
    }

    /// 作者。書いていなければ無い。
    pub fn 作者(&self) -> Option<&空でない文字列> {
        self.作者.as_ref()
    }
}
