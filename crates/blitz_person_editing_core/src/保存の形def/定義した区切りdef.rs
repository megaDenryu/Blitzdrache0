//! 定義した区切り: このクレートが定義する、人物定義の最上位の4つの区切り。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 定義した区切りとは、このクレートが定義する人物定義の最上位の区切り(見出し・プロフィール・つながり・RPG の会話)のどれかのことである。
/// これ以外の区切りは、読み飛ばし、名前だけを結果に残す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 定義した区切り {
    /// 見出しの区切り。
    見出し,
    /// プロフィールの区切り。
    プロフィール,
    /// つながりの区切り。
    つながり,
    /// RPG の会話の区切り。
    RPGの会話,
}

impl M不変Data for 定義した区切り {}
impl MValueObject for 定義した区切り {}

impl 定義した区切り {
    const 全部: [Self; 4] = [Self::見出し, Self::プロフィール, Self::つながり, Self::RPGの会話];

    /// ファイルの最上位のキーとして書く、区切りの名前。
    pub const fn 名前(self) -> &'static str {
        match self {
            Self::見出し => "見出し",
            Self::プロフィール => "プロフィール",
            Self::つながり => "つながり",
            Self::RPGの会話 => "RPG の会話",
        }
    }

    // 最上位のキーが定義した区切りの名前なら、その区切りを返す。
    pub(super) fn find名前が一致する区切り(名前: &str) -> Option<Self> {
        Self::全部.into_iter().find(|区切り| 区切り.名前() == 名前)
    }
}

impl fmt::Display for 定義した区切り {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.write_str(self.名前())
    }
}
