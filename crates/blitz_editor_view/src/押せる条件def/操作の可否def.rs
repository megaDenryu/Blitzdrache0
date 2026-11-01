//! 操作の可否: 操作の行とボタンを押せるかと、押せないときに利用者へ見せる理由の文。
//! 押せない理由の文は、編集の受け付けが答える文と、再生の入口が答える文で、同じ型(`押せない理由の文`)である。理由の型を2つ持つと、押せない見た目の説明へ出す所が2か所になるためである。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};

use crate::押せない理由の文;

/// 操作の可否とは、操作の行とボタンを押せるか、押せないか、利用者へ見せる理由の文を添えて押せないかのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 操作の可否 {
    /// 押せる。
    押せる,
    /// 押せない。理由の文を見せない(ファイルを開いていないなど、見た目と宣言の説明で足りる押せなさ)。
    押せない,
    /// 理由の文を添えて押せない(編集の受け付けが受け付けないなど)。
    理由を添えて押せない(押せない理由の文),
}
impl M不変Data for 操作の可否 {}
impl MValueObject for 操作の可否 {}

impl 操作の可否 {
    /// 押せるか。
    pub(crate) fn 押せるか(&self) -> bool {
        matches!(self, Self::押せる)
    }

    /// 理由の文があれば、説明の頭に「理由: 」として添えた説明を返す。理由が無ければ説明のままである。
    pub(crate) fn 説明に理由を添える(&self, 説明: Cow<'static, str>) -> Cow<'static, str> {
        match self {
            Self::理由を添えて押せない(理由) => Cow::Owned(format!("{}: {説明}", 理由.表記())),
            Self::押せる | Self::押せない => 説明,
        }
    }

    /// 理由の文。理由を添えていなければ無い。
    pub(crate) fn 理由(&self) -> Option<&押せない理由の文> {
        match self {
            Self::理由を添えて押せない(理由) => Some(理由),
            Self::押せる | Self::押せない => None,
        }
    }
}
