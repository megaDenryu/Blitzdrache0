//! メッシュの面List: 位相つきのメッシュが持つ面の列を、面の番号の空間の持ち主として包み、頂点の位置だけが違うメッシュどうしで複製せず `Arc` で共有して読む値。
//! `メッシュの面` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。`Arc` で包むのはメッシュの持ち方であり、この値は `Arc` を扱うメソッドを持たない。
//! 番号で面を読むメソッドと、番号付きで並べるメソッドは、この値が持つ。添字で読む `as_slice` はクレートの中だけに開く。`Deref` と `Index<usize>` は実装しない。

use blitz_design::M共有される不変Data;

use super::{メッシュの面, 面の番号};

/// メッシュの面Listとは、1つのメッシュの面を、メッシュの中の面の番号の順に並べた列を、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq)]
pub struct メッシュの面List(Vec<メッシュの面>);

impl M共有される不変Data for メッシュの面List {}

impl メッシュの面List {
    pub(super) fn from面list(面list: Vec<メッシュの面>) -> Self {
        Self(面list)
    }

    /// 指定した番号の面を返す。前提: 番号がこのメッシュの面の列の範囲内にある(`iter面の番号と面` から得た番号であれば満たす)。
    pub fn 面(&self, 番号: 面の番号) -> &メッシュの面 {
        &self.0[番号.添字()]
    }

    /// 面を、番号とともに並び順に取り出す。
    pub fn iter面の番号と面(&self) -> impl Iterator<Item = (面の番号, &メッシュの面)> {
        self.0.iter().enumerate().map(|(添字, 面)| (面の番号::from添字(添字), 面))
    }

    /// 面を並び順に取り出す。
    pub fn iter(&self) -> std::slice::Iter<'_, メッシュの面> {
        self.0.iter()
    }

    /// 面の数。
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// 面が1つも無いか。
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    // 面の列を、添字で読めるスライスで返す。添字がメッシュの中の面の番号である。添字を計算で決める処理(鏡像の並びの規則)など、クレートの中で添字による読み取りが要る所だけが使う。
    pub(crate) fn as_slice(&self) -> &[メッシュの面] {
        &self.0
    }
}

impl<'a> IntoIterator for &'a メッシュの面List {
    type Item = &'a メッシュの面;
    type IntoIter = std::slice::Iter<'a, メッシュの面>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
