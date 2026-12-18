//! @explain 人物定義: 1人の人物の、誰かを表す定義。位置と見た目は持たない。

use blitz_design::{MEntity, M不変Data, M不変Entity};
use blitz_editor_core::ファイルの拡張子;

use crate::{人物のRPGの会話, 人物のつながり, 人物のプロフィール, 人物の名前, 人物の見出し, 人物の識別子};

/// @explain @contract 人物定義とは、1人の人物について、見出し(識別子と名前と作者)・プロフィール・つながり・RPG の会話の4つの区切りで書く、人物の定義のことである。
/// 見出しだけが必ず要り、ほかの区切りは省いてよい。区切りを省くことと、空の区切りを書くことは同じである。位置と見た目は持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 人物定義 {
    見出し: 人物の見出し,
    プロフィール: 人物のプロフィール,
    つながり: 人物のつながり,
    rpgの会話: 人物のRPGの会話,
}

impl M不変Data for 人物定義 {}
impl M不変Entity for 人物定義 {}

impl MEntity for 人物定義 {
    type 識別子 = 人物の識別子;

    fn 識別子(&self) -> &人物の識別子 {
        self.見出し.識別子()
    }
}

impl 人物定義 {
    /// @explain 人物定義のファイルに付ける拡張子。人物のフォルダーは、この拡張子のファイルだけを人物定義として読む。
    pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new("blitzperson");

    /// @explain 見出しから作る。プロフィールとつながりと RPG の会話は空である。
    pub fn new(見出し: 人物の見出し) -> Self {
        Self {
            見出し,
            プロフィール: 人物のプロフィール::default(),
            つながり: 人物のつながり::default(),
            rpgの会話: 人物のRPGの会話::default(),
        }
    }

    #[must_use]
    pub fn withプロフィール(self, プロフィール: 人物のプロフィール) -> Self {
        Self { プロフィール, ..self }
    }

    #[must_use]
    pub fn withつながり(self, つながり: 人物のつながり) -> Self {
        Self { つながり, ..self }
    }

    #[must_use]
    pub fn with_rpgの会話(self, rpgの会話: 人物のRPGの会話) -> Self {
        Self { rpgの会話, ..self }
    }

    pub fn from4つの区切り(見出し: 人物の見出し, プロフィール: 人物のプロフィール, つながり: 人物のつながり, rpgの会話: 人物のRPGの会話) -> Self {
        Self {
            見出し, プロフィール, つながり, rpgの会話
        }
    }

    /// @explain 見出し・プロフィール・つながり・RPG の会話の4つの区切りを、この順に取り出す。
    pub fn into4つの区切り(self) -> (人物の見出し, 人物のプロフィール, 人物のつながり, 人物のRPGの会話) {
        (self.見出し, self.プロフィール, self.つながり, self.rpgの会話)
    }

    pub fn 見出し(&self) -> &人物の見出し {
        &self.見出し
    }

    pub fn プロフィール(&self) -> &人物のプロフィール {
        &self.プロフィール
    }

    pub fn つながり(&self) -> &人物のつながり {
        &self.つながり
    }

    pub fn rpgの会話(&self) -> &人物のRPGの会話 {
        &self.rpgの会話
    }

    /// @explain 人物の識別子(見出しのキャラのID)。
    pub fn 識別子(&self) -> &人物の識別子 {
        self.見出し.識別子()
    }

    /// @explain 人物の名前(見出しの名前)。
    pub fn 名前(&self) -> &人物の名前 {
        self.見出し.名前()
    }
}
