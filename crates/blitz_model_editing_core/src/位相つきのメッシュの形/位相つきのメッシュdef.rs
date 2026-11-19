//! 位相つきのメッシュ本体。頂点と面と、面から決まる辺と、属性を持つ。作る関数は組み立て器だけである。

use std::collections::{BTreeMap, HashSet};

use blitz_design::{MEntity, M共有される不変Data};

use super::{メッシュの辺, メッシュの面, メッシュの頂点, 辺の番号, 面の番号, 頂点の番号};
use crate::{グループの名前, 属性の値の列, 属性の名前, 属性の鍵, 要素の領域, 辺の両端, 頂点の識別子};

/// 位相つきのメッシュとは、識別子と位置を持つ頂点Listと、識別子と角Listを持つ面Listと、面の角から決まる辺Listと、要素ごとの値の列である属性を持つメッシュのことである。
/// 大きい値であり、層ごとの計算の結果が複製せずに `Arc` で共有して読むので、`M共有される不変Data` を名乗り、`Clone` を持たない。位置の型が `Eq` を持たないので、`PartialEq` だけを持つ。
/// 属性は(名前・領域)を鍵にして持ち、値の列の長さは領域の要素の数に等しい。
#[derive(Debug, PartialEq)]
pub struct 位相つきのメッシュ {
    頂点list: Vec<メッシュの頂点>,
    面list: Vec<メッシュの面>,
    辺list: Vec<メッシュの辺>,
    属性map: BTreeMap<属性の鍵, 属性の値の列>,
}

impl M共有される不変Data for 位相つきのメッシュ {}

impl 位相つきのメッシュ {
    /// 検めた頂点と面から、辺を求めて、属性を持たないメッシュを作る。メッシュの組み立て器だけが使う。辺は、面を並びの順に、角を並びの順に見て、初めて現れた順に並べる。
    pub(super) fn from確認済みの頂点と面(頂点list: Vec<メッシュの頂点>, 面list: Vec<メッシュの面>) -> Self {
        let 辺list = calc面の角から辺list(&面list);
        Self {
            頂点list,
            面list,
            辺list,
            属性map: BTreeMap::new(),
        }
    }

    /// 属性の集まりを持たせたメッシュ。操作の組み立て器だけが使い、入力の属性を要素の引き継ぎで流した値の列を渡す。
    /// 前提: 属性の値の列の長さが、鍵の領域の要素の数に等しい。破れていればプログラムの誤りとして panic する。
    #[must_use]
    pub(super) fn with属性の集まり(mut self, 属性map: BTreeMap<属性の鍵, 属性の値の列>) -> Self {
        for (鍵, 値) in &属性map {
            assert!(値.長さ() == self.calc要素の数(鍵.領域()), "属性の値の列の長さは、領域の要素の数に等しい不変条件が破れている: {鍵:?}");
        }
        self.属性map = 属性map;
        self
    }

    /// 頂点の並び。並びの添字が、このメッシュの中の頂点の番号である。
    pub fn 頂点list(&self) -> &[メッシュの頂点] {
        &self.頂点list
    }

    /// 面の並び。並びの添字が、このメッシュの中の面の番号である。
    pub fn 面list(&self) -> &[メッシュの面] {
        &self.面list
    }

    /// 辺の並び。面の角から決まり、同じ辺は初めて現れた1回だけを残して作るので、重ならない。並びの添字が、このメッシュの中の辺の番号である。
    pub fn 辺list(&self) -> &[メッシュの辺] {
        &self.辺list
    }

    /// 番号の頂点。前提: 番号がこのメッシュの頂点の並びの中にある(このメッシュの面の角か、頂点を順に取り出す口から得た番号は満たす)。
    pub fn 頂点(&self, 番号: 頂点の番号) -> &メッシュの頂点 {
        &self.頂点list[番号.添字()]
    }

    /// 番号の面。前提: 番号がこのメッシュの面の並びの中にある(面を順に取り出す口から得た番号は満たす)。
    pub fn 面(&self, 番号: 面の番号) -> &メッシュの面 {
        &self.面list[番号.添字()]
    }

    /// 番号の辺。前提: 番号がこのメッシュの辺の並びの中にある(辺を順に取り出す口から得た番号は満たす)。
    pub fn 辺(&self, 番号: 辺の番号) -> &メッシュの辺 {
        &self.辺list[番号.添字()]
    }

    /// 頂点を、番号と一緒に並びの順に取り出す。
    pub fn iter頂点の番号と頂点(&self) -> impl Iterator<Item = (頂点の番号, &メッシュの頂点)> {
        self.頂点list.iter().enumerate().map(|(添字, 頂点)| (頂点の番号::from添字(添字), 頂点))
    }

    /// 面を、番号と一緒に並びの順に取り出す。
    pub fn iter面の番号と面(&self) -> impl Iterator<Item = (面の番号, &メッシュの面)> {
        self.面list.iter().enumerate().map(|(添字, 面)| (面の番号::from添字(添字), 面))
    }

    /// 辺を、番号と一緒に並びの順に取り出す。
    pub fn iter辺の番号と辺(&self) -> impl Iterator<Item = (辺の番号, &メッシュの辺)> {
        self.辺list.iter().enumerate().map(|(添字, 辺)| (辺の番号::from添字(添字), 辺))
    }

    /// 面の角を、頂点の識別子の並びへ変える。並びは面の角と同じ向きである。前提: 面がこのメッシュの面である。
    pub fn 面の角の頂点の識別子list(&self, 面: &メッシュの面) -> Vec<頂点の識別子> {
        面.角list().iter().map(|番号| self.頂点(*番号).識別子().clone()).collect()
    }

    /// 辺の両端を、両端の頂点の識別子の組へ変える。前提: 辺がこのメッシュの辺である。
    pub fn 辺の両端(&self, 辺: &メッシュの辺) -> 辺の両端 {
        let 一方 = self.頂点(辺.小さい方の端()).識別子().clone();
        let 他方 = self.頂点(辺.大きい方の端()).識別子().clone();
        match 辺の両端::try_from両端の頂点(一方, 他方) {
            Ok(両端) => 両端,
            Err(理由) => panic!("メッシュの辺は異なる2つの頂点を結ぶ不変条件が破れている: {理由}"),
        }
    }

    /// 鍵の属性の値の列。属性が無ければ無し。
    pub fn 属性(&self, 鍵: &属性の鍵) -> Option<&属性の値の列> {
        self.属性map.get(鍵)
    }

    /// 名前の付いたグループの、名前と領域の組を、鍵の順に並べる。選択は含まない。
    pub fn グループの名前list(&self) -> Vec<(グループの名前, 要素の領域)> {
        self.属性map
            .keys()
            .filter_map(|鍵| match 鍵.名前() {
                属性の名前::グループ(名前) => Some((名前.clone(), 鍵.領域())),
                属性の名前::選択 => None,
            })
            .collect()
    }

    // 頂点の数。上限(100万)と比べる計算に使うので、u64 で返す。
    pub(crate) fn calc頂点数(&self) -> u64 {
        u64::try_from(self.頂点list.len()).unwrap_or(u64::MAX)
    }

    // 領域の要素の数。
    pub(crate) fn calc要素の数(&self, 領域: 要素の領域) -> usize {
        match 領域 {
            要素の領域::頂点 => self.頂点list.len(),
            要素の領域::辺 => self.辺list.len(),
            要素の領域::面 => self.面list.len(),
        }
    }

    // 頂点と面と辺と属性を複製した、同じ内容のメッシュ。大きい値の複製なので、入力をそのまま渡せるときは `Arc` を共有して使い、これは使わない。
    #[must_use]
    pub(crate) fn to複製したメッシュ(&self) -> Self {
        Self {
            頂点list: self.頂点list.clone(),
            面list: self.面list.clone(),
            辺list: self.辺list.clone(),
            属性map: self.属性map.clone(),
        }
    }

    // 属性を1つ置いた(同じ鍵があれば置き換えた)メッシュ。頂点と面と辺とほかの属性は複製して引き継ぐ。前提: 値の列の長さが、鍵の領域の要素の数に等しい。
    #[must_use]
    pub(crate) fn with属性を置いた(&self, 鍵: 属性の鍵, 値: 属性の値の列) -> Self {
        let mut メッシュ = self.to複製したメッシュ();
        assert!(値.長さ() == メッシュ.calc要素の数(鍵.領域()), "属性の値の列の長さは、領域の要素の数に等しくなければならない: {鍵:?}");
        メッシュ.属性map.insert(鍵, 値);
        メッシュ
    }

    // 選択の属性を、新しい選択へ置き直したメッシュ。今の選択の属性は全部の領域から外し、新しい選択があれば、その領域だけに置く。前提: 新しい選択の値の列の長さが、領域の要素の数に等しい。
    #[must_use]
    pub(crate) fn with選択を置き直した(&self, 新しい選択: Option<(要素の領域, 属性の値の列)>) -> Self {
        let mut メッシュ = self.to複製したメッシュ();
        メッシュ.属性map.retain(|鍵, _| *鍵.名前() != 属性の名前::選択);
        match 新しい選択 {
            Some((領域, 値)) => メッシュ.with属性を置いた(属性の鍵::from名前と領域(属性の名前::選択, 領域), 値),
            None => メッシュ,
        }
    }
}

// 面の角の並びの隣り合う2つの頂点(最後の角と最初の角も隣り合う)を辺とし、同じ辺を最初の1回だけ残す。
fn calc面の角から辺list(面list: &[メッシュの面]) -> Vec<メッシュの辺> {
    let mut 現れた辺set = HashSet::new();
    let mut 辺list = Vec::new();
    for 面 in 面list {
        let 角list = 面.角list();
        for (添字, 角) in 角list.iter().enumerate() {
            let 次の角 = 角list[(添字 + 1) % 角list.len()];
            let 辺 = メッシュの辺::from隣り合う2つの頂点(*角, 次の角);
            if 現れた辺set.insert(辺) {
                辺list.push(辺);
            }
        }
    }
    辺list
}
