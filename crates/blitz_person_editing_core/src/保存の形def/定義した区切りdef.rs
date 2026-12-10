//! 定義した区切り: このクレートが定義する、人物定義の最上位の4つの区切り。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{人物のプロフィール, 人物定義};

/// 定義した区切りとは、このクレートが定義する人物定義の最上位の区切り(見出し・プロフィール・つながり・RPG の会話)のどれかのことである。
/// これ以外の区切りは知らない区切りであり、書かれた文字のまま持ち、保存で書き戻す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    pub(super) const 全部: [Self; 4] = [Self::見出し, Self::プロフィール, Self::つながり, Self::RPGの会話];

    /// ファイルの最上位のキーとして書く、区切りの名前。
    pub const fn 名前(self) -> &'static str {
        match self {
            Self::見出し => "見出し",
            Self::プロフィール => "プロフィール",
            Self::つながり => "つながり",
            Self::RPGの会話 => "RPG の会話",
        }
    }

    // 区切りに書くものが、人物定義に1つでもあるか。見出しは必ず書くので、いつも真である。
    pub(super) fn 定義に中身があるか(self, 定義: &人物定義) -> bool {
        match self {
            Self::見出し => true,
            Self::プロフィール => *定義.プロフィール() != 人物のプロフィール::default(),
            Self::つながり => !定義.つながり().相手list().is_empty(),
            Self::RPGの会話 => !定義.rpgの会話().場面list().is_empty(),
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
