//! @explain 書かれた区切り: 人物定義の最上位にファイルで書かれていた区切り1つ。このクレートが定義した区切りか、知らない区切りかの2通りである。

use blitz_design::{MValueObject, M不変Data};

use super::{定義した区切り, 知らない区切り};

/// @explain 書かれた区切りとは、人物定義の最上位に書かれていた区切り1つのことである。定義した区切りは名前だけを持ち、中身は人物定義が持つ。知らない区切りは名前と書かれた文字を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum 書かれた区切り {
    定義した(定義した区切り),
    知らない(知らない区切り),
}

impl M不変Data for 書かれた区切り {}
impl MValueObject for 書かれた区切り {}

impl 書かれた区切り {
    // @explain 定義した区切りなら、その区切りを返す。
    pub(super) fn find定義した区切り(&self) -> Option<定義した区切り> {
        match self {
            Self::定義した(区切り) => Some(*区切り),
            Self::知らない(_) => None,
        }
    }

    // @explain 知らない区切りなら、その区切りを返す。
    pub(super) fn find知らない区切り(&self) -> Option<&知らない区切り> {
        match self {
            Self::定義した(_) => None,
            Self::知らない(区切り) => Some(区切り),
        }
    }
}
