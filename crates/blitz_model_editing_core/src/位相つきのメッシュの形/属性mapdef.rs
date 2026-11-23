//! 属性Map: メッシュが持つ属性を、鍵ごとに保持する部分。メッシュの頂点と面と辺からは独立した、属性だけをまとめる型である。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務。型を分ける): 属性の鍵と値の列だけを私有のフィールドに持ち、頂点と面と辺には触れない。メッシュは属性の格納と読み取りをこの型へ任せ、領域の要素の数との突き合わせだけを持つ。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use crate::{グループの名前, 属性の名前, 属性の鍵, 属性の値List, 要素の領域};

/// 属性Mapとは、メッシュが持つ属性を、属性の鍵ごとに1つずつ持つ対応表のことである。値の列の長さが領域の要素の数に等しいことは、要素の数を知るメッシュが確かめる。
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct 属性Map {
    map: BTreeMap<属性の鍵, 属性の値List>,
}

impl M不変Data for 属性Map {}
impl MValueObject for 属性Map {}

impl 属性Map {
    // 鍵と値の列の対応表から作る。値の列の長さの確認は、メッシュの側で済んでいる。
    pub(super) fn from鍵と値listのmap(map: BTreeMap<属性の鍵, 属性の値List>) -> Self {
        Self { map }
    }

    // 指定した鍵の値の列を返す。無ければ `None` を返す。
    pub(super) fn 値list(&self, 鍵: &属性の鍵) -> Option<&属性の値List> {
        self.map.get(鍵)
    }

    // 全部の属性を、鍵の順に取り出す。
    pub(super) fn iter鍵と値list(&self) -> impl Iterator<Item = (&属性の鍵, &属性の値List)> {
        self.map.iter()
    }

    // 名前の付いたグループの、名前と領域の組を、鍵の順に並べて返す。選択とスキンウェイトと UV は含まない。グループは要素の領域にだけ置ける(値の種類の不変条件)ので、要素の領域で返す。
    pub(super) fn グループの名前list(&self) -> Vec<(グループの名前, 要素の領域)> {
        self.map
            .keys()
            .filter_map(|鍵| match 鍵.名前() {
                属性の名前::グループ(名前) => 鍵.領域().要素の領域().map(|領域| (名前.clone(), 領域)),
                属性の名前::選択 | 属性の名前::スキンウェイト | 属性の名前::UV => None,
            })
            .collect()
    }

    // 属性を1つ置いた(同じ鍵があれば置き換えた)属性Mapを返す。
    #[must_use]
    pub(super) fn with置いた(mut self, 鍵: 属性の鍵, 値: 属性の値List) -> Self {
        self.map.insert(鍵, 値);
        self
    }

    // 選択の属性を、全部の領域から外した属性Map。
    #[must_use]
    pub(super) fn with選択を外した(&self) -> Self {
        let map = self.map.iter().filter(|(鍵, _)| *鍵.名前() != 属性の名前::選択).map(|(鍵, 値)| (鍵.clone(), 値.clone())).collect();
        Self { map }
    }
}
