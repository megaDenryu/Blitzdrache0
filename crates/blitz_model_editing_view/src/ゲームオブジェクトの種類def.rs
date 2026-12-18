//! @explain @purpose @see ゲームオブジェクトの種類: 画面がゲームオブジェクトを見分ける種類と形の有無。
//! 木の一覧の行の種類の記号と、インスペクターの種類の表記を、この型のメソッドが答える。分類をここ1か所で行うので、記号と表記が別々の分け方にならない。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::記号;
use blitz_prefab_editing_core::ゲームオブジェクト;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ゲームオブジェクトの種類 {
    プレハブのインスタンス,
    /// @explain 整理用ゲームオブジェクト(ローカル変換を持たない)。
    整理用,
    形を持たないTransform付き,
    形を持つTransform付き,
}

impl M不変Data for ゲームオブジェクトの種類 {}
impl MValueObject for ゲームオブジェクトの種類 {}

impl ゲームオブジェクトの種類 {
    pub(crate) fn fromゲームオブジェクト(ゲームオブジェクト: &ゲームオブジェクト) -> Self {
        match ゲームオブジェクト {
            ゲームオブジェクト::整理用(_) => Self::整理用,
            ゲームオブジェクト::プレハブのインスタンス(_) => Self::プレハブのインスタンス,
            ゲームオブジェクト::Transform付き(_) => match ゲームオブジェクト.find形のコンポーネントが指す形() {
                Some(_) => Self::形を持つTransform付き,
                None => Self::形を持たないTransform付き,
            },
        }
    }

    /// @explain 木の一覧の行に出す種類の記号。整理用・形を持つ Transform付き・形を持たない Transform付き・プレハブのインスタンスが、それぞれの記号を持つ。
    pub(crate) fn 記号(self) -> 記号 {
        match self {
            Self::プレハブのインスタンス => 記号::プレハブのインスタンス,
            Self::整理用 => 記号::整理用のゲームオブジェクト,
            Self::形を持つTransform付き => 記号::形を持つゲームオブジェクト,
            Self::形を持たないTransform付き => 記号::形を持たないゲームオブジェクト,
        }
    }

    /// @explain @purpose インスペクターに出す種類の表記。整理用だけに「整理用の」を添え、形の有無では表記を分けない(形のコンポーネントを付け外しするたびに表記が替わらないため)。
    pub(crate) fn 表記(self) -> &'static str {
        match self {
            Self::プレハブのインスタンス => "プレハブのインスタンス",
            Self::整理用 => "整理用のゲームオブジェクト",
            Self::形を持つTransform付き | Self::形を持たないTransform付き => "ゲームオブジェクト",
        }
    }
}
