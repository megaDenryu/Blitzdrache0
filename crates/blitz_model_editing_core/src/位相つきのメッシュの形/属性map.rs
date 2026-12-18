//! @explain @purpose @contract 属性Map: メッシュが持つ属性を、鍵ごとに保持する部分。メッシュの頂点と面と辺からは独立した、属性だけをまとめる型である。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務。型を分ける): 属性の鍵と値の列だけを非公開のフィールドに持ち、頂点と面と辺には触れない。メッシュは属性の格納と読み取りをこの型へ任せ、領域の要素の数との突き合わせだけを持つ。
//! メッシュは属性Mapを `Arc` で持ち、頂点の位置だけが違うメッシュどうしで1つの実体を共有して読む。属性は要素ごとの値の列で大きいので、渡すたびに複製しないよう `M共有される不変Data` を名乗り、`Clone` を持たない。属性を置き換えるときは、新しい属性Mapを作る。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::M共有される不変Data;

use super::選択の参照;
use crate::属性::選択の属性;
use crate::{グループの名前, 属性の値List, 属性の名前, 属性の鍵, 要素の領域};

/// @explain 属性Mapとは、メッシュが持つ属性を、属性の鍵ごとに1つずつ持つ対応表のことである。値の列の長さが領域の要素の数に等しいことは、要素の数を知るメッシュが確認する。
/// 属性を読むメソッド(値の列・鍵の順の全一覧・グループの名前・選択)はこの型が持ち、メッシュは `属性map` で、この型への参照を返す。
#[derive(Debug, PartialEq, Default)]
pub struct 属性Map {
    map: BTreeMap<属性の鍵, 属性の値List>,
}

impl M共有される不変Data for 属性Map {}

impl 属性Map {
    // @explain @contract 鍵と値の列の対応表から作る。値の列の長さの確認は、メッシュの側で済んでいる。
    pub(super) fn from鍵と値listのmap(map: BTreeMap<属性の鍵, 属性の値List>) -> Self {
        Self { map }
    }

    pub fn 値list(&self, 鍵: &属性の鍵) -> Option<&属性の値List> {
        self.map.get(鍵)
    }

    pub fn iter鍵と値list(&self) -> impl Iterator<Item = (&属性の鍵, &属性の値List)> {
        self.map.iter()
    }

    /// @explain @contract 名前の付いたグループの、名前と領域の組を、鍵の順に並べて返す。選択とスキンウェイトと UV と材質は含まない。グループは要素の領域にだけ置ける(値の種類の不変条件)ので、要素の領域で返す。
    pub fn グループの名前list(&self) -> Vec<(グループの名前, 要素の領域)> {
        self.map
            .keys()
            .filter_map(|鍵| match 鍵.名前() {
                属性の名前::グループ(名前) => 鍵.領域().要素の領域().map(|領域| (名前.clone(), 領域)),
                属性の名前::選択 | 属性の名前::スキンウェイト | 属性の名前::UV | 属性の名前::材質 => None,
            })
            .collect()
    }

    /// @explain @contract 選択を、複製せずに借りて返す。選択の属性を持つ領域は最大1つである(選ぶ操作は最大1つの領域にだけ選択を置く)。選択が無いか、値の種類が真偽でなければ `None` を返す。
    pub fn find選択の参照(&self) -> Option<選択の参照<'_>> {
        要素の領域::全部.into_iter().find_map(|領域| {
            let 鍵 = 属性の鍵::from名前と領域(属性の名前::選択, 領域);
            self.map.get(&鍵)?.真偽list().map(|選ばれているかlist| 選択の参照::from領域と選ばれているかlist(領域, 選ばれているかlist))
        })
    }

    // @explain 選択を、複製した選択の属性として返す。選択が無ければ `None` を返す。選択を作り直して置く操作が使う。
    pub(crate) fn find選択の属性(&self) -> Option<選択の属性> {
        self.find選択の参照().map(|参照| 参照.to選択の属性())
    }

    // @explain 値の種類が真偽の属性の数。選択(領域ごとに高々1つ)と、名前の付いたグループを数える。
    pub(crate) fn calc真偽listの数(&self) -> usize {
        self.map.values().filter(|値| 値.真偽list().is_some()).count()
    }

    // @explain @contract スキンウェイトの属性が持つ骨の重みの組の合計。割り当て無しの頂点は組を数えない。
    pub(crate) fn calcスキンウェイトの組の数(&self) -> usize {
        self.map
            .values()
            .filter_map(属性の値List::スキンウェイトlist)
            .flatten()
            .fold(0_usize, |合計, ウェイト| 合計.saturating_add(ウェイト.割り当てた骨の数()))
    }

    // @explain @contract UV の属性が持つ面の角の UV の合計。未設定の面の角も数える(列の長さが面の角の数に等しい)。
    pub(crate) fn calc面の角のuvの数(&self) -> usize {
        self.map.values().filter_map(属性の値List::uvlist).fold(0_usize, |合計, uvlist| 合計.saturating_add(uvlist.len()))
    }

    // @explain 共有している属性Mapへ属性を1つ置いた(同じ鍵があれば置き換えた)属性Mapを返す。ほかのメッシュと共有していなければ、値の列を複製せずに置く。共有していれば、置く鍵以外の鍵の値の列を複製して新しく作る。
    #[must_use]
    pub(super) fn with属性を置いた(self: Arc<Self>, 鍵: 属性の鍵, 値: 属性の値List) -> Self {
        let mut map = match Arc::try_unwrap(self) {
            Ok(属性map) => 属性map.map,
            Err(共有している) => 共有している.map.iter().filter(|(置いてある鍵, _)| **置いてある鍵 != 鍵).map(|(鍵, 値)| (鍵.clone(), 値.clone())).collect(),
        };
        map.insert(鍵, 値);
        Self { map }
    }

    // @explain 選択の属性を、全部の領域から外した属性Map。
    #[must_use]
    pub(super) fn with選択を外した(&self) -> Self {
        let map = self.map.iter().filter(|(鍵, _)| *鍵.名前() != 属性の名前::選択).map(|(鍵, 値)| (鍵.clone(), 値.clone())).collect();
        Self { map }
    }
}
