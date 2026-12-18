//! @explain @purpose @see メッシュの面の角List: 1つのメッシュの面の角を、面の角の並び順に数え、番号付きで取り出し、識別子の列への変換、識別子の集合と番号の集合の相互変換、および面ごとの区切りを行うために、メッシュの面の列と頂点の列(`メッシュの面List` と `メッシュの頂点List`)を借りて読む値。
//! この型が持つのは、面の角の並び順の定義と、その並び順での数え方・番号の振り方・番号と識別子の読み替えである。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務。型を分ける): 面の角を読む処理が読むのは面の列と頂点の列だけで、辺と属性は読まない。メッシュを丸ごと借りず、この2つの列だけを借りて、読む範囲を型で限る。
//! 面の角の並び順は、面の列の順に、各面の角の列をたどった順である。メッシュは面ごとの最初の面の角の番号を持たず、必要な処理がその場で面の列から計算する。属性を持たないメッシュの記憶容量や計算コストを増やさないためである。
//! 識別子の集合と番号の集合の変換は、集合に入っている面の角だけ識別子を作る。画面が、選んだ面の角の識別子を、描画や出来事のたびに、メッシュの全部の面の角の識別子を作らずに読み替えるためである。

use std::collections::{BTreeSet, HashSet};

use blitz_design::MEntity;

use super::{メッシュの面List, メッシュの頂点List, 面の番号, 頂点の番号};
use crate::{面の角の番号, 面の角の識別子, 面の識別子};

/// @explain @purpose メッシュの面の角Listとは、1つのメッシュの面の角を、面の列の順に各面の角の列をたどった順(面の角の並び順)に並べたものを、メッシュの面の列と頂点の列(`メッシュの面List` と `メッシュの頂点List`)を借りて読む値のことである。
/// 値の列を借りているため、設計解釈マーカーを付けない。この型は参照だけを持つ `Copy` なので、メソッドは値で受け取り、返す反復子はメッシュの借用の寿命まで使える。
#[derive(Debug, Clone, Copy)]
pub struct メッシュの面の角List<'メッシュ> {
    面list: &'メッシュ メッシュの面List,
    頂点list: &'メッシュ メッシュの頂点List,
}

impl<'メッシュ> メッシュの面の角List<'メッシュ> {
    // @contract @explain 同じメッシュの面の列と頂点の列から作る。メッシュのメソッド `面の角list` だけが使う。別々のメッシュの面の列と頂点の列を組み合わせると、面の角が指す頂点の番号が頂点の列の外を指しうるため、`位相つきのメッシュの形` の外へ出さない。
    pub(super) fn from面listと頂点list(面list: &'メッシュ メッシュの面List, 頂点list: &'メッシュ メッシュの頂点List) -> Self {
        Self { 面list, 頂点list }
    }

    pub fn calc面の角の数(self) -> usize {
        self.面list.iter().map(|面| 面.角list().len()).sum()
    }

    pub fn iter面の角(self) -> impl Iterator<Item = (面の角の番号, 面の番号, 頂点の番号)> + 'メッシュ {
        self.面list
            .iter()
            .enumerate()
            .flat_map(|(添字, 面)| {
                let 番号 = 面の番号::from添字(添字);
                面.角list().iter().map(move |角| (番号, *角))
            })
            .enumerate()
            .map(|(添字, (面, 頂点))| (面の角の番号::from添字(添字), 面, 頂点))
    }

    /// @explain 面の角を、面の角の識別子の列へ変換する。順序は面の角の並び順である。
    pub fn calc面の角の識別子list(self) -> Vec<面の角の識別子> {
        self.iter面の角().map(|(_, 面, 頂点)| self.calc面の角の識別子(面, 頂点)).collect()
    }

    /// @explain 渡した面の角の識別子の集合のうち、このメッシュに含まれる面の角について、その番号の集合を返す。集合の識別子が持つ面と同じ面の面の角だけ識別子を作って、集合に入っているかを調べる。
    pub fn to面の角の番号set(self, 識別子set: &BTreeSet<面の角の識別子>) -> BTreeSet<面の角の番号> {
        let 面set: HashSet<&面の識別子> = 識別子set.iter().map(面の角の識別子::面).collect();
        self.iter面の角()
            .filter(|(_, 面, _)| 面set.contains(self.面list.面(*面).識別子()))
            .filter(|(_, 面, 頂点)| 識別子set.contains(&self.calc面の角の識別子(*面, *頂点)))
            .map(|(面の角, _, _)| 面の角)
            .collect()
    }

    pub fn to面の角の識別子set(self, 番号set: &BTreeSet<面の角の番号>) -> BTreeSet<面の角の識別子> {
        self.iter面の角().filter(|(面の角, _, _)| 番号set.contains(面の角)).map(|(_, 面, 頂点)| self.calc面の角の識別子(面, 頂点)).collect()
    }

    /// @explain @contract 面の角の番号を、面ごとに区切って取り出す。面の並び順に、各面の角の並び順で並べる。`iter面の角` と同じ順である。
    pub fn iter面ごとの面の角の番号(self) -> impl Iterator<Item = impl ExactSizeIterator<Item = 面の角の番号> + Clone> + 'メッシュ {
        let mut 先頭 = 0;
        self.面list.iter().map(move |面| {
            let 終わり = 先頭 + 面.角list().len();
            let 範囲 = 先頭..終わり;
            先頭 = 終わり;
            範囲.map(面の角の番号::from添字)
        })
    }

    // @explain 面と、角の頂点から、面の角の識別子を作る。
    fn calc面の角の識別子(self, 面: 面の番号, 頂点: 頂点の番号) -> 面の角の識別子 {
        面の角の識別子::from面と頂点(self.面list.面(面).識別子().clone(), self.頂点list.頂点(頂点).識別子().clone())
    }
}
