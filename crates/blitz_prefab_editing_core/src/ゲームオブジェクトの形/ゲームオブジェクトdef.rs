//! ゲームオブジェクト: ゲームオブジェクトの木のノードが持つ中身を、種類で分けた値。
//! 子・ローカル変換・コンポーネント・参照先を持つ種類の区別をここで扱う。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断3。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

use super::{Transform付きゲームオブジェクト, 整理用ゲームオブジェクト};
use crate::{ゲームオブジェクトの名前, ローカル変換};

/// ゲームオブジェクトとは、ゲームオブジェクトの木のノードが持つ種類別の値のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum ゲームオブジェクト {
    /// 別のプレハブを配置する木の葉。
    プレハブのインスタンス {
        /// 木の一覧で用いる名前。
        名前: ゲームオブジェクトの名前,
        /// 親の空間での置き方。
        ローカル変換: ローカル変換,
        /// 配置するプレハブ。
        参照先: crate::アセットの識別子,
    },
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
            Self::プレハブのインスタンス { 名前, .. } => 名前,
            Self::整理用(整理用) => 整理用.名前(),
            Self::Transform付き(transform付き) => transform付き.名前(),
        }
    }

    /// Transform付きゲームオブジェクトなら、その中身。整理用とインスタンスにはコンポーネントがない。
    pub fn find_transform付き(&self) -> Option<&Transform付きゲームオブジェクト> {
        match self {
            Self::整理用(_) | Self::プレハブのインスタンス { .. } => None,
            Self::Transform付き(transform付き) => Some(transform付き),
        }
    }

    /// 親の空間でのローカル変換。ローカル変換を持たない種類(整理用)なら None を返す。
    pub fn ローカル変換(&self) -> Option<ローカル変換> {
        match self {
            Self::整理用(_) => None,
            Self::Transform付き(物) => Some(物.ローカル変換()),
            Self::プレハブのインスタンス { ローカル変換, .. } => Some(*ローカル変換),
        }
    }

    /// 子を木に配置できるか。
    pub fn 子を持てるか(&self) -> bool {
        match self {
            Self::整理用(_) | Self::Transform付き(_) => true,
            Self::プレハブのインスタンス { .. } => false,
        }
    }

    /// 配置したプレハブの参照先。
    pub fn インスタンスの参照先(&self) -> Option<crate::アセットの識別子> {
        match self {
            Self::整理用(_) | Self::Transform付き(_) => None,
            Self::プレハブのインスタンス { 参照先, .. } => Some(*参照先),
        }
    }

    pub(crate) fn withローカル変換(&self, ローカル変換: ローカル変換) -> Option<Self> {
        match self {
            Self::整理用(_) => None,
            Self::Transform付き(物) => Some(Self::Transform付き(物.withローカル変換(ローカル変換))),
            Self::プレハブのインスタンス { 名前, 参照先, .. } => Some(Self::プレハブのインスタンス {
                名前: 名前.clone(),
                ローカル変換,
                参照先: *参照先,
            }),
        }
    }

    /// 全部のコンポーネントが指す形。コンポーネントを持たない種類なら空である。同じ形を2回以上返すことがある。
    pub fn iter指す形(&self) -> impl Iterator<Item = 形の識別子> + '_ {
        self.find_transform付き().into_iter().flat_map(|transform付き| transform付き.コンポーネントlist().iter指す形())
    }

    /// 形のコンポーネントが指す形。画面が映す形である。形のコンポーネントを持たないか、整理用なら None を返す。
    pub fn find形のコンポーネントが指す形(&self) -> Option<形の識別子> {
        self.find_transform付き()?.コンポーネントlist().find形のコンポーネント().map(|形のコンポーネント| 形のコンポーネント.形())
    }

    /// 名前を置き換えた値。
    #[must_use]
    pub fn with名前(&self, 名前: ゲームオブジェクトの名前) -> Self {
        match self {
            Self::プレハブのインスタンス { ローカル変換, 参照先, .. } => Self::プレハブのインスタンス {
                名前,
                ローカル変換: *ローカル変換,
                参照先: *参照先,
            },
            Self::整理用(_) => Self::整理用(整理用ゲームオブジェクト::from名前(名前)),
            Self::Transform付き(transform付き) => Self::Transform付き(transform付き.with名前(名前)),
        }
    }
}
