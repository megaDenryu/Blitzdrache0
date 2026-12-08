//! メッシュの頂点List: 位相つきのメッシュが持つ頂点の列を、頂点の番号の空間の持ち主として包む値。
//! 頂点の番号は、この値が持つ列の中の位置である。番号で頂点を読むメソッドと、番号付きで並べるメソッドは、この値が持つ。添字(`usize`)で読むメソッド `as_slice` は、クレートの中だけに開く。クレートの外は、列の型のメソッドとしては、番号の型で読むか全部を順に読むかの2つしか持たない(`iter` が返す標準の反復子から添字で読む道は塞いでいない)。
//! `Deref` と `Index<usize>` は実装しない。実装すると、生の添字で別の領域の列を読み取り違える誤りを、型が防げなくなるためである。

use blitz_design::M不変Data;

use super::{メッシュの頂点, 頂点の番号};

/// メッシュの頂点Listとは、1つのメッシュの頂点を、メッシュの中の頂点の番号の順に並べた列のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct メッシュの頂点List(Vec<メッシュの頂点>);

impl M不変Data for メッシュの頂点List {}

impl メッシュの頂点List {
    // 頂点の列から作る。メッシュだけが使う。番号の型を作れるのは `位相つきのメッシュの形` の中だけなので、この値を作るメソッドも外へ出さない。
    pub(super) fn from頂点list(頂点list: Vec<メッシュの頂点>) -> Self {
        Self(頂点list)
    }

    /// 指定した番号の頂点を返す。前提: 番号がこのメッシュの頂点の列の範囲内にある(このメッシュの面の角か、`iter頂点の番号と頂点` から得た番号であれば満たす)。
    pub fn 頂点(&self, 番号: 頂点の番号) -> &メッシュの頂点 {
        &self.0[番号.添字()]
    }

    /// 頂点を、番号とともに並び順に取り出す。
    pub fn iter頂点の番号と頂点(&self) -> impl Iterator<Item = (頂点の番号, &メッシュの頂点)> {
        self.0.iter().enumerate().map(|(添字, 頂点)| (頂点の番号::from添字(添字), 頂点))
    }

    /// 頂点を並び順に取り出す。
    pub fn iter(&self) -> std::slice::Iter<'_, メッシュの頂点> {
        self.0.iter()
    }

    /// 頂点の数。
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// 頂点が1つも無いか。
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    // 頂点の列を、添字で読めるスライスで返す。添字がこのメッシュの頂点の番号である。添字を計算で決める処理(鏡像の並びの規則)・スライスとの比較と複製・UV の写し直しの事前計算が並べて持つ頂点の添字で位置を読む所が使う。
    pub(crate) fn as_slice(&self) -> &[メッシュの頂点] {
        &self.0
    }
}

impl<'a> IntoIterator for &'a メッシュの頂点List {
    type Item = &'a メッシュの頂点;
    type IntoIter = std::slice::Iter<'a, メッシュの頂点>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
