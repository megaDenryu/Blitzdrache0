//! @explain @see 材質の層: 面へ材質を割り当て、割り当ての表(面の識別子から材質の識別子への表)を持つ属性の層。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断7・判断16。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{材質の割り当て, 材質の割り当てMap, 材質の層の生成Error};
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{材質Map, 材質の識別子, 面の材質, 面の識別子};

/// @explain @purpose @contract 材質の層とは、面へ材質を割り当て、割り当ての表(面の識別子から材質の識別子への表)を持つ属性の層のことである。既定の値は空の表を持つ材質の層であり、層を足すコマンドで足すときに使う。
/// この層を入力のメッシュに当てると、面ごとに、表にその面の識別子があればその材質を、無ければ入力の面の材質を設定した材質の属性を持つメッシュになる。形は変えない。下の層が変わっても、同じ識別子の面は割り当てを引き継ぎ、入力に無くなった面の項目は表に残す(下の層を戻すと同じ識別子の面が戻るため)。
/// 表は `BTreeMap` ではなく、識別子が持つハッシュで探す表で持つ。面の識別子の `Ord` は中身を比較するため、面ごとに探索するたびに識別子の中身を比較することになるからである。中身は「選んだ面へ材質を割り当てる」コマンドだけが書き換える。
/// 表は `材質の割り当てMap` に包んで `Arc` で持つ。層の積み重ねを複製するたびに表を複製しないためと、前に計算した同じ層の表と同一かを `Arc` の同一性で低コストに比較するためである(`要素と属性が位置に依らない操作`)。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 材質の層 {
    割り当てmap: Arc<材質の割り当てMap>,
}

impl M不変Data for 材質の層 {}
impl MValueObject for 材質の層 {}

impl 材質の層 {
    /// @explain 表が持つ割り当ての数を返す。入力に無くなった面の項目も数える。モデル編集のパネルの行に、割り当て数の要約として表示する。
    pub fn 割り当ての数(&self) -> usize {
        self.割り当てmap().len()
    }

    /// @explain @contract 表の項目(面と、その面に割り当てた材質)を取り出す。項目ごとに面の識別子を複製する。並べる順序は定めない(決まった順が必要な保存では `保存する順の割り当てlist` を使う)。入力に無くなった面の項目も含む。
    pub fn iter割り当て(&self) -> impl Iterator<Item = 材質の割り当て> + '_ {
        self.割り当てmap().iter().map(|(面, 材質)| 材質の割り当て::from面と材質(面.clone(), *材質))
    }

    /// @explain @purpose 表が、指定した材質をいずれかの面へ割り当てているかを返す。参照中の材質を削除するコマンドを拒むために使う。
    pub fn 材質を指すか(&self, 材質: 材質の識別子) -> bool {
        self.割り当てmap().values().any(|割り当てた材質| *割り当てた材質 == 材質)
    }

    /// @explain 表が指す材質のうち、材質Mapに無いものを、材質の識別子の順で最初の1つだけ探す。すべて材質Mapにあれば `None` を返す。
    pub fn find材質mapに無い材質(&self, 材質map: &材質Map) -> Option<材質の識別子> {
        self.割り当てmap().values().copied().filter(|材質| 材質map.find材質(*材質).is_none()).min()
    }

    // @explain @contract 材質の割り当ての列から作る。同じ面を2回含めばエラーを返す。保存の形から読み込むときに使う。
    pub(crate) fn try_from割り当てlist(割り当てlist: Vec<材質の割り当て>) -> Result<Self, 材質の層の生成Error> {
        let mut 割り当てmap = 識別子を鍵にするMap::default();
        割り当てmap.reserve(割り当てlist.len());
        for 割り当て in 割り当てlist {
            let 材質 = 割り当て.材質();
            if 割り当てmap.insert(割り当て.into面(), 材質).is_some() {
                return Err(材質の層の生成Error::同じ面へ2回割り当てた);
            }
        }
        Ok(Self::from割り当てmap(割り当てmap))
    }

    // @explain 選んだ面へ、指定の割り当てを反映した材質の層を返す。`割り当てあり` なら表へ置き(前の割り当てを置き換え)、`未割り当て` なら表から外す(その面は入力の面の材質を通す)。ほかの面の項目は変えない。
    #[must_use]
    pub(crate) fn with選んだ面へ割り当てた<'面>(&self, 選んだ面list: impl IntoIterator<Item = &'面 面の識別子>, 割り当て: 面の材質) -> Self {
        let mut 割り当てmap = self.割り当てmap().clone();
        for 面 in 選んだ面list {
            match 割り当て {
                面の材質::割り当てあり(材質) => {
                    割り当てmap.insert(面.clone(), 材質);
                }
                面の材質::未割り当て => {
                    割り当てmap.remove(面);
                }
            }
        }
        Self::from割り当てmap(割り当てmap)
    }

    // @explain @purpose 割り当てた材質の識別子を、渡した付け替えで置き換えた材質の層。面と割り当ての数は変えない。材質Mapの識別子の付け方が違う別のファイルへ形を写すときに使う。
    #[must_use]
    pub(crate) fn with材質の識別子を付け替えた(&self, 付け替え: &impl Fn(材質の識別子) -> 材質の識別子) -> Self {
        Self::from割り当てmap(self.割り当てmap().iter().map(|(面, 材質)| (面.clone(), 付け替え(*材質))).collect())
    }

    // @explain 割り当ての表。計算と保存の順の並べ替えが読む。
    pub(super) fn 割り当てmap(&self) -> &識別子を鍵にするMap<面の識別子, 材質の識別子> {
        self.割り当てmap.割り当てmap()
    }

    // @explain 割り当ての表から作る。識別子の実体を揃える計算が使う。
    pub(super) fn from割り当てmap(割り当てmap: 識別子を鍵にするMap<面の識別子, 材質の識別子>) -> Self {
        Self {
            割り当てmap: Arc::new(材質の割り当てMap::from割り当てmap(割り当てmap)),
        }
    }
}
