//! @explain 属性の値List: 領域の要素の列と同じ長さの、値の列。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の名前, 属性の鍵, 属性の領域, 要素の領域, 面の材質, 面の材質List, 面の角のUV, 面の角のUVList, 頂点のスキンウェイト, 頂点のスキンウェイトList};

/// @explain @contract 属性の値Listとは、ある領域の要素の列と同じ長さの、要素ごとの値の列のことである。長さがその領域の要素の数に等しいことは、メッシュの不変条件である。
/// 値の種類は、真偽とスキンウェイトと UV と面の材質である。スキンウェイトと UV は実数を含むので、この型は `Eq` を持たない。
#[derive(Debug, Clone)]
pub enum 属性の値List {
    /// @explain 要素ごとの真偽。選択とグループが使う。
    真偽(Vec<bool>),
    /// @explain 頂点ごとのスキンウェイト。名前がスキンウェイトの、頂点の領域の属性が使う。`Arc` で持ち、メッシュを複製するときに列をコピーしない。
    スキンウェイト(Arc<頂点のスキンウェイトList>),
    /// @explain 面の角ごとの UV。名前が UV の、面の角の領域の属性が使う。`Arc` で持ち、メッシュを複製するときに列をコピーしない。
    UV(Arc<面の角のUVList>),
    /// @explain 面ごとの材質。名前が材質の、面の領域の属性が使う。`Arc` で持ち、メッシュを複製するときに列をコピーしない。
    材質(Arc<面の材質List>),
}

// @explain @purpose `Arc` で持つ選択肢(スキンウェイト・UV・材質)は、同じ `Arc` なら中身を比べない(メッシュの複製が共有した列どうしを比べるとき、列の長さに比例する比較を避けるため)。`スキンウェイトの控えdef.rs` の比較と同じ形である。
impl PartialEq for 属性の値List {
    fn eq(&self, 他: &Self) -> bool {
        match (self, 他) {
            (Self::真偽(列), Self::真偽(他の列)) => 列 == 他の列,
            (Self::スキンウェイト(列), Self::スキンウェイト(他の列)) => Arc::ptr_eq(列, 他の列) || 列 == 他の列,
            (Self::UV(列), Self::UV(他の列)) => Arc::ptr_eq(列, 他の列) || 列 == 他の列,
            (Self::材質(列), Self::材質(他の列)) => Arc::ptr_eq(列, 他の列) || 列 == 他の列,
            (Self::真偽(_) | Self::スキンウェイト(_) | Self::UV(_) | Self::材質(_), _) => false,
        }
    }
}

impl M不変Data for 属性の値List {}
impl MValueObject for 属性の値List {}

impl 属性の値List {
    pub fn 長さ(&self) -> usize {
        match self {
            Self::真偽(列) => 列.len(),
            Self::スキンウェイト(列) => 列.ウェイトlist().len(),
            Self::UV(列) => 列.uvlist().len(),
            Self::材質(列) => 列.面の材質list().len(),
        }
    }

    /// @explain 真偽の列を、要素の並び順で参照する。値の種類が真偽でなければ `None` を返す。
    pub fn 真偽list(&self) -> Option<&[bool]> {
        match self {
            Self::真偽(列) => Some(列),
            Self::スキンウェイト(_) | Self::UV(_) | Self::材質(_) => None,
        }
    }

    /// @explain スキンウェイトの列を、頂点の並び順で参照する。値の種類がスキンウェイトでなければ `None` を返す。
    pub fn スキンウェイトlist(&self) -> Option<&[頂点のスキンウェイト]> {
        self.共有しているスキンウェイトlist().map(|列| 列.ウェイトlist())
    }

    /// @explain スキンウェイトの列を、複製せずに共有するための `Arc` を借りて返す。値の種類がスキンウェイトでなければ `None` を返す。
    pub(crate) fn 共有しているスキンウェイトlist(&self) -> Option<&Arc<頂点のスキンウェイトList>> {
        match self {
            Self::スキンウェイト(列) => Some(列),
            Self::真偽(_) | Self::UV(_) | Self::材質(_) => None,
        }
    }

    /// @explain UV の列を、面の角の並び順で参照する。値の種類が UV でなければ `None` を返す。
    pub fn uvlist(&self) -> Option<&[面の角のUV]> {
        self.共有しているuvlist().map(|列| 列.uvlist())
    }

    /// @explain UV の列を、複製せずに共有するための `Arc` を借りて返す。値の種類が UV でなければ `None` を返す。
    pub fn 共有しているuvlist(&self) -> Option<&Arc<面の角のUVList>> {
        match self {
            Self::UV(列) => Some(列),
            Self::真偽(_) | Self::スキンウェイト(_) | Self::材質(_) => None,
        }
    }

    /// @explain 面の材質の列を、面の並び順で参照する。値の種類が面の材質でなければ `None` を返す。
    pub fn 面の材質list(&self) -> Option<&[面の材質]> {
        self.共有している面の材質list().map(|列| 列.面の材質list())
    }

    /// @explain 面の材質の列を、複製せずに共有するための `Arc` を借りて返す。値の種類が面の材質でなければ `None` を返す。
    pub fn 共有している面の材質list(&self) -> Option<&Arc<面の材質List>> {
        match self {
            Self::材質(列) => Some(列),
            Self::真偽(_) | Self::スキンウェイト(_) | Self::UV(_) => None,
        }
    }

    // @contract @explain 値の種類が、鍵の名前と領域に合うか。選択とグループは要素の領域の真偽の列であり、スキンウェイトは頂点の領域のスキンウェイトの列であり、UV は面の角の領域の UV の列であり、材質は面の領域の面の材質の列である。メッシュに属性を置くときの不変条件の確認に使う。
    pub(crate) fn 鍵に合う種類か(&self, 鍵: &属性の鍵) -> bool {
        match (鍵.名前(), self) {
            (属性の名前::選択 | 属性の名前::グループ(_), Self::真偽(_)) => 鍵.領域().要素の領域().is_some(),
            (属性の名前::スキンウェイト, Self::スキンウェイト(_)) => 鍵.領域() == 属性の領域::要素(要素の領域::頂点),
            (属性の名前::UV, Self::UV(_)) => 鍵.領域() == 属性の領域::面の角,
            (属性の名前::材質, Self::材質(_)) => 鍵.領域() == 属性の領域::要素(要素の領域::面),
            (属性の名前::選択 | 属性の名前::グループ(_), Self::スキンウェイト(_) | Self::UV(_) | Self::材質(_))
            | (属性の名前::スキンウェイト, Self::真偽(_) | Self::UV(_) | Self::材質(_))
            | (属性の名前::UV, Self::真偽(_) | Self::スキンウェイト(_) | Self::材質(_))
            | (属性の名前::材質, Self::真偽(_) | Self::スキンウェイト(_) | Self::UV(_)) => false,
        }
    }
}
