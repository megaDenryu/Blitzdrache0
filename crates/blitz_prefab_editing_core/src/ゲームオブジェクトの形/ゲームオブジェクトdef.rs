//! ゲームオブジェクト: ゲームオブジェクトの木のノードが持つ中身を、種類で分けた値。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断3。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

use super::{Transform付きゲームオブジェクト, 整理用ゲームオブジェクト};
use crate::ゲームオブジェクトの名前;

/// ゲームオブジェクトとは、ゲームオブジェクトの木のノードの中身を、整理用ゲームオブジェクトかTransform付きゲームオブジェクトのどちらかで表したもののことである。どちらの種類も子を持てる。
#[derive(Debug, Clone, PartialEq)]
pub enum ゲームオブジェクト {
    /// 整理用ゲームオブジェクト。
    整理用(整理用ゲームオブジェクト),
    /// Transform付きゲームオブジェクト。
    Transform付き(Transform付きゲームオブジェクト),
}

impl M不変Data for ゲームオブジェクト {}
impl MValueObject for ゲームオブジェクト {}

impl ゲームオブジェクト {
    /// 名前。
    pub fn 名前(&self) -> &ゲームオブジェクトの名前 {
        match self {
            Self::整理用(整理用) => 整理用.名前(),
            Self::Transform付き(transform付き) => transform付き.名前(),
        }
    }

    /// Transform付きゲームオブジェクトなら、その中身。整理用なら None を返す。
    pub fn find_transform付き(&self) -> Option<&Transform付きゲームオブジェクト> {
        match self {
            Self::整理用(_) => None,
            Self::Transform付き(transform付き) => Some(transform付き),
        }
    }

    /// 形のコンポーネントが指す形。形のコンポーネントを持たないか、整理用なら None を返す。
    pub fn find指す形(&self) -> Option<形の識別子> {
        self.find_transform付き().and_then(|transform付き| transform付き.コンポーネントlist().find指す形())
    }

    /// 名前を置き換えた値。
    #[must_use]
    pub fn with名前(&self, 名前: ゲームオブジェクトの名前) -> Self {
        match self {
            Self::整理用(_) => Self::整理用(整理用ゲームオブジェクト::from名前(名前)),
            Self::Transform付き(transform付き) => Self::Transform付き(transform付き.with名前(名前)),
        }
    }
}
