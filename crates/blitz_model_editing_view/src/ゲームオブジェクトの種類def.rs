//! ゲームオブジェクトの種類: 画面がゲームオブジェクトを見分ける3つの区別(整理用・形を持たない Transform付き・形を持つ Transform付き)。
//! 木の一覧の行の種類の記号と、インスペクターの種類の表記を、この型のメソッドが答える。分類をここ1か所で行うので、記号と表記が別々の分け方にならない。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::ゲームオブジェクト;

/// ゲームオブジェクトの種類とは、ゲームオブジェクトが整理用か、形を持たない Transform付きか、形を持つ Transform付きかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ゲームオブジェクトの種類 {
    /// 整理用ゲームオブジェクト(ローカル変換を持たない)。
    整理用,
    /// 形のコンポーネントを持たない Transform付きゲームオブジェクト。
    形を持たないTransform付き,
    /// 形のコンポーネントを持つ Transform付きゲームオブジェクト。
    形を持つTransform付き,
}

impl M不変Data for ゲームオブジェクトの種類 {}
impl MValueObject for ゲームオブジェクトの種類 {}

impl ゲームオブジェクトの種類 {
    /// ゲームオブジェクトの中身から種類を決める。
    pub(crate) fn fromゲームオブジェクト(ゲームオブジェクト: &ゲームオブジェクト) -> Self {
        match (ゲームオブジェクト.find_transform付き(), ゲームオブジェクト.find形のコンポーネントが指す形()) {
            (None, _) => Self::整理用,
            (Some(_), Some(_)) => Self::形を持つTransform付き,
            (Some(_), None) => Self::形を持たないTransform付き,
        }
    }

    /// 木の一覧の行に出す種類の記号。整理用は「◇」、形を持つ Transform付きは「■」、形を持たない Transform付きは「◆」である。
    pub(crate) fn 記号(self) -> &'static str {
        match self {
            Self::整理用 => "◇",
            Self::形を持つTransform付き => "■",
            Self::形を持たないTransform付き => "◆",
        }
    }

    /// インスペクターに出す種類の表記。
    pub(crate) fn 表記(self) -> &'static str {
        match self {
            Self::整理用 => "整理用ゲームオブジェクト(ローカル変換を持たない)",
            Self::形を持つTransform付き | Self::形を持たないTransform付き => "Transform付きゲームオブジェクト",
        }
    }
}
