//! 属性の値List: 領域の要素の並びと同じ長さの、値の列。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の名前, 属性の鍵, 属性の領域, 要素の領域, 面の角のUV, 頂点のスキンウェイト};

/// 属性の値Listとは、ある領域の要素の列と同じ長さの、要素ごとの値の列のことである。長さがその領域の要素の数に等しいことは、メッシュの不変条件である。
/// 値の種類は、真偽とスキンウェイトと UV である。スキンウェイトと UV は実数を含むので、この型は `Eq` を持たない。
#[derive(Debug, Clone, PartialEq)]
pub enum 属性の値List {
    /// 要素ごとの真偽。選択とグループが使う。
    真偽(Vec<bool>),
    /// 頂点ごとのスキンウェイト。名前がスキンウェイトの、頂点の領域の属性が使う。
    スキンウェイト(Vec<頂点のスキンウェイト>),
    /// 面の角ごとの UV。名前が UV の、面の角の領域の属性が使う。`Arc` で持ち、UV のパネルの控えが複製せずに共有して読む。
    UV(Arc<[面の角のUV]>),
}

impl M不変Data for 属性の値List {}
impl MValueObject for 属性の値List {}

impl 属性の値List {
    /// 値の列の長さ。
    pub fn 長さ(&self) -> usize {
        match self {
            Self::真偽(列) => 列.len(),
            Self::スキンウェイト(列) => 列.len(),
            Self::UV(列) => 列.len(),
        }
    }

    /// 真偽の列を、要素の並び順で参照する。値の種類が真偽でなければ `None` を返す。
    pub fn 真偽list(&self) -> Option<&[bool]> {
        match self {
            Self::真偽(列) => Some(列),
            Self::スキンウェイト(_) | Self::UV(_) => None,
        }
    }

    /// スキンウェイトの列を、頂点の並び順で参照する。値の種類がスキンウェイトでなければ `None` を返す。
    pub fn スキンウェイトlist(&self) -> Option<&[頂点のスキンウェイト]> {
        match self {
            Self::スキンウェイト(列) => Some(列),
            Self::真偽(_) | Self::UV(_) => None,
        }
    }

    /// UV の列を、面の角の並び順で参照する。値の種類が UV でなければ `None` を返す。
    pub fn uvlist(&self) -> Option<&[面の角のUV]> {
        match self {
            Self::UV(列) => Some(列),
            Self::真偽(_) | Self::スキンウェイト(_) => None,
        }
    }

    /// UV の列を、複製せずに共有して読むための `Arc` を借りて返す。値の種類が UV でなければ `None` を返す。
    pub fn 共有しているuvlist(&self) -> Option<&Arc<[面の角のUV]>> {
        match self {
            Self::UV(列) => Some(列),
            Self::真偽(_) | Self::スキンウェイト(_) => None,
        }
    }

    // 値の種類が、鍵の名前と領域に合うか。選択とグループは要素の領域の真偽の列であり、スキンウェイトは頂点の領域のスキンウェイトの列であり、UV は面の角の領域の UV の列である。メッシュに属性を置くときの不変条件の確かめに使う。
    pub(crate) fn 鍵に合う種類か(&self, 鍵: &属性の鍵) -> bool {
        match (鍵.名前(), self) {
            (属性の名前::選択 | 属性の名前::グループ(_), Self::真偽(_)) => 鍵.領域().要素の領域().is_some(),
            (属性の名前::スキンウェイト, Self::スキンウェイト(_)) => 鍵.領域() == 属性の領域::要素(要素の領域::頂点),
            (属性の名前::UV, Self::UV(_)) => 鍵.領域() == 属性の領域::面の角,
            (属性の名前::選択 | 属性の名前::グループ(_), Self::スキンウェイト(_) | Self::UV(_)) | (属性の名前::スキンウェイト, Self::真偽(_) | Self::UV(_)) | (属性の名前::UV, Self::真偽(_) | Self::スキンウェイト(_)) => {
                false
            }
        }
    }
}
