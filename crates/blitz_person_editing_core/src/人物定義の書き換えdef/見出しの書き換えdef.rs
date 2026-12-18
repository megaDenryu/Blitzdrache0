//! @explain 見出しの書き換え: 人物の見出しの1つの欄を置き換える書き換え。適用すると、元の欄へ戻す逆の書き換えが得られる。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名前, 人物の見出し, 人物の識別子, 空でない文字列};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 見出しの書き換え {
    名前を置き換える(人物の名前),
    作者を置き換える(Option<空でない文字列>),
    識別子を置き換える(人物の識別子),
}

impl M不変Data for 見出しの書き換え {}
impl MValueObject for 見出しの書き換え {}

impl 見出しの書き換え {
    // @explain @contract 見出しへ適用し、適用した後の見出しと、適用の前へ戻す逆の書き換えを返す。失敗しない。
    pub(crate) fn apply見出し(self, 見出し: 人物の見出し) -> (人物の見出し, Self) {
        match self {
            Self::名前を置き換える(名前) => {
                let 逆の書き換え = Self::名前を置き換える(見出し.名前().clone());
                (見出し.with名前(名前), 逆の書き換え)
            }
            Self::作者を置き換える(作者) => {
                let 逆の書き換え = Self::作者を置き換える(見出し.作者().cloned());
                (見出し.with作者の欄(作者), 逆の書き換え)
            }
            Self::識別子を置き換える(識別子) => {
                let 逆の書き換え = Self::識別子を置き換える(見出し.識別子().clone());
                (見出し.with識別子(識別子), 逆の書き換え)
            }
        }
    }
}
