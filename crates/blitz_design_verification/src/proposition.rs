//! @explain @see 命題とは、設計について真偽を問う式のことである(Issue #173。層3の本体)。
//!
//! 原子・否定・連言・選言・含意(第1段階)と全称・存在(第2段階)を1つの列挙で持つ。段階は実装の順序であって除外ではなく、
//! 量化を後から別の型として足すと、検証器の側も「量化の無い命題」と「量化のある命題」の2つの入口を持つことになる。
//! 含意・全称・存在の選択肢は、項の役を名前で読み分けるためにそれぞれ名前の付いた型(含意命題・全称命題・存在命題)を運ぶ。
//!
//! 命題は真偽の値を持たない。真偽を答えるのは検証器であり、しかも答えは3値(証明済み・反証済み・未決定)である。
//! 参照: `_doc/設計/設計オントロジー.md` 第7節。

mod nonempty;
#[path = "proposition/全称命題def.rs"]
mod 全称命題def;
#[path = "proposition/含意命題def.rs"]
mod 含意命題def;
#[path = "proposition/存在命題def.rs"]
mod 存在命題def;

pub use nonempty::{非空の命題List, 非空の命題Listの生成Error};
pub use 全称命題def::全称命題;
pub use 含意命題def::含意命題;
pub use 存在命題def::存在命題;

use super::原子命題def::原子命題;
use super::量化の語彙::{束縛変数, 量化の対象集合};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 命題 {
    /// @explain @purpose それ以上分解しない最小の主張。原子命題は項を3つまで持って他の選択肢より大きく、列挙全体を膨らませないため箱に入れる。
    原子(Box<原子命題>),
    否定(Box<命題>),
    /// @explain @contract 一覧の全部が成り立つ。積載物が非空であるため、項を1件も見ない連言は表現できない。
    連言(非空の命題List),
    /// @explain @contract 一覧のいずれか1つが成り立つ。積載物が非空であるため、項を1件も見ない選言は表現できない。
    選言(非空の命題List),
    含意(含意命題),
    全称(全称命題),
    存在(存在命題),
}

impl 命題 {
    pub fn 原子から組む(原子: 原子命題) -> Self {
        Self::原子(Box::new(原子))
    }

    #[must_use]
    pub fn 否定する(self) -> Self {
        Self::否定(Box::new(self))
    }

    /// @contract @purpose 連言を組む。0件の一覧は、要求を1件も見ないまま証明済みになる偽の証明であるため、失敗で拒む。
    pub fn try_連言を組む(項一覧: Vec<Self>) -> Result<Self, 非空の命題Listの生成Error> {
        Ok(Self::連言(非空の命題List::try_new(項一覧)?))
    }

    /// @contract @purpose 選言を組む。0件の一覧は恒偽であり、否定の下で何も見ずに証明済みを作るため、失敗で拒む。
    pub fn try_選言を組む(項一覧: Vec<Self>) -> Result<Self, 非空の命題Listの生成Error> {
        Ok(Self::選言(非空の命題List::try_new(項一覧)?))
    }

    pub fn 含意を組む(前件: Self, 後件: Self) -> Self {
        Self::含意(含意命題::new(前件, 後件))
    }

    pub fn 全称を組む(束縛: 束縛変数, 量化の対象集合: 量化の対象集合, 本体: Self) -> Self {
        Self::全称(全称命題::new(束縛, 量化の対象集合, 本体))
    }

    pub fn 存在を組む(束縛: 束縛変数, 量化の対象集合: 量化の対象集合, 本体: Self) -> Self {
        Self::存在(存在命題::new(束縛, 量化の対象集合, 本体))
    }

    /// @explain 人が読む1行の表記。命題の集合の報告と反例の説明がこの表記を使う。
    pub fn 表記(&self) -> String {
        match self {
            Self::原子(原子) => 原子.表記(),
            Self::否定(本体) => format!("NOT ({})", 本体.表記()),
            Self::連言(項一覧) => Self::一覧を綴る(項一覧.一覧(), " AND "),
            Self::選言(項一覧) => Self::一覧を綴る(項一覧.一覧(), " OR "),
            Self::含意(含意) => 含意.表記(),
            Self::全称(全称) => 全称.表記(),
            Self::存在(存在) => 存在.表記(),
        }
    }

    fn 一覧を綴る(項一覧: &[Self], 区切り: &str) -> String {
        let 文字列一覧: Vec<String> = 項一覧.iter().map(|項| format!("({})", 項.表記())).collect();
        文字列一覧.join(区切り)
    }
}
