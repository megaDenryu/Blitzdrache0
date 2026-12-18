//! @explain 描くときは選択を借り、識別子が必要な編集操作だけで選択を識別子へ写す。
use super::シーンビューで扱う形;
use crate::選択の出どころdef::選択の出どころ;
use blitz_design::{MEntity, MValueObject, M不変Data};
use blitz_model_editing_core::{位相つきのメッシュ, 要素の領域, 選んだ要素, 選んだ要素の番号, 選択の参照};
use std::borrow::Cow;

/// @explain 選択の要約とは、選んでいる要素の領域と、その領域で選んだ要素の数(1以上)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 選択の要約 {
    領域: 要素の領域,
    数: usize,
}

impl M不変Data for 選択の要約 {}
impl MValueObject for 選択の要約 {}

impl 選択の要約 {
    pub(crate) fn 領域(self) -> 要素の領域 {
        self.領域
    }

    pub(crate) fn 数(self) -> usize {
        self.数
    }
}

#[derive(Clone, Copy)]
pub(crate) enum 扱う形の選択<'形> {
    箱(選択の参照<'形>),
    パネル(&'形 選んだ要素),
}

impl<'形> シーンビューで扱う形<'形> {
    /// @explain 選択の出どころに応じて選択を取得し、空の選択は表示と編集のどちらでも無し(None)として扱う。
    pub(crate) fn find扱う形の選択(&self) -> Option<扱う形の選択<'形>> {
        self.選択().filter(|選択| 選択.into選択の要約().is_some())
    }

    pub(crate) fn find選択の要約(&self) -> Option<選択の要約> {
        self.選択()?.into選択の要約()
    }

    fn 選択(&self) -> Option<扱う形の選択<'形>> {
        match self.見せ方.選択の出どころ() {
            選択の出どころ::箱の選択の属性(_) => self.メッシュ().属性map().find選択の参照().map(扱う形の選択::箱),
            選択の出どころ::シェイプキーで選んだ頂点 { 選んだ頂点, .. } => 選んだ頂点.map(扱う形の選択::パネル),
            選択の出どころ::無し => None,
        }
    }

    /// @explain 編集操作へ渡す識別子の集合。箱の属性からは識別子を集め、パネルの集合は借りる。
    pub fn find今の選択(&self) -> Option<Cow<'形, 選んだ要素>> {
        match self.find扱う形の選択()? {
            扱う形の選択::箱(..) => self.メッシュ().選択().map(Cow::Owned),
            扱う形の選択::パネル(選択) => Some(Cow::Borrowed(選択)),
        }
    }
}

impl 扱う形の選択<'_> {
    fn into選択の要約(self) -> Option<選択の要約> {
        let 要約 = match self {
            Self::箱(選択) => 選択の要約 {
                領域: 選択.領域(), 数: 選択.選んだ数()
            },
            Self::パネル(選択) => 選択の要約 {
                領域: 選択.領域(), 数: 選択.要素の数()
            },
        };
        (要約.数 != 0).then_some(要約)
    }

    /// @explain @purpose 選択を、扱う形のメッシュの要素の番号で表す。選択できる領域は1種類なので、対応する領域の選択肢を1つ返す。
    pub(crate) fn to選んだ要素の番号(self, メッシュ: &位相つきのメッシュ) -> 選んだ要素の番号 {
        match self {
            Self::箱(選択) => 選択.to選んだ要素の番号(),
            Self::パネル(選んだ要素::頂点(集合)) => 選んだ要素の番号::頂点(メッシュ.頂点list().iter頂点の番号と頂点().filter(|(_, 頂点)| 集合.contains(頂点.識別子())).map(|(番号, _)| 番号).collect()),
            Self::パネル(選んだ要素::辺(集合)) => 選んだ要素の番号::辺(メッシュ.辺list().iter辺の番号と辺().filter(|(_, 要素)| 集合.contains(&メッシュ.辺の両端(要素))).map(|(番号, _)| 番号).collect()),
            Self::パネル(選んだ要素::面(集合)) => 選んだ要素の番号::面(メッシュ.面list().iter面の番号と面().filter(|(_, 要素)| 集合.contains(要素.識別子())).map(|(番号, _)| 番号).collect()),
        }
    }
}
