//! @explain @purpose @see メッシュの辺List: 位相つきのメッシュが持つ辺の列と、両端の頂点の番号から辺の番号を探す索引。頂点の位置だけが違うメッシュどうしで複製せず `Arc` で共有して読む。
//! `メッシュの辺` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。
//! 番号で辺を読むメソッドと、番号付きで並べるメソッドと、両端から辺の番号を探すメソッドは、この値が持つ。`Deref` と `Index<usize>` は実装せず、`Arc` を扱うメソッドも持たない(`Arc` で共有するのはメッシュの持ち方である)。
//! 辺の列は面の角から作る。作るときにはハッシュ表を使わず、両端の頂点の番号から辺を探す索引も同時に作る。索引は、頂点ごとに、その頂点を小さい方の端に持つ辺を、辺の番号でつないだ列をたどる形である。1つの頂点を小さい方の端に持つ辺は、普通の面では数本なので、たどる手間は小さい。

use blitz_design::M共有される不変Data;

use super::{メッシュの辺, メッシュの面, 辺の番号, 頂点の番号};

/// @explain @contract メッシュの辺Listとは、1つのメッシュの、面の角から決まる重ならない辺を、メッシュの中の辺の番号の順に並べた列と、両端の頂点の番号から辺の番号を探す索引の組を、`Arc` で共有して読む1つの実体として包んだもののことである。
/// 索引は辺の列から決まる値なので、等しさは辺の列だけで比べる。
#[derive(Debug)]
pub struct メッシュの辺List {
    辺list: Vec<メッシュの辺>,
    索引: 両端から辺を探す索引,
}

// @explain 両端から辺を探す索引とは、頂点ごとに、その頂点を小さい方の端に持つ辺を、辺の番号でつないだ列のことである。辺の列を作るあいだだけ、辺をつなぎ足す。
#[derive(Debug)]
struct 両端から辺を探す索引 {
    最後につないだ辺list: Vec<Option<辺の番号>>, // 頂点の番号の順。その頂点を小さい方の端に持つ辺のうち、最後につないだ辺
    前につないだ辺list: Vec<Option<辺の番号>>,   // 辺の番号の順。同じ頂点を小さい方の端に持つ、1つ前につないだ辺
}

impl M共有される不変Data for メッシュの辺List {}

impl PartialEq for メッシュの辺List {
    fn eq(&self, 他: &Self) -> bool {
        self.辺list == 他.辺list
    }
}

impl メッシュの辺List {
    /// @explain @contract 面の角の列の隣り合う2つの頂点(最後の角と最初の角も隣り合う)を辺とし、同じ辺を最初の1回だけ残して並べる。面と角をそれぞれ先頭から順に見て、初めて現れた順に並べる。
    /// 前提: 面の角は、頂点の数より小さい番号で、同じ面の中で同じ頂点を2回使わない(組み立て器が確認する)。
    pub(super) fn from面list(面list: &[メッシュの面], 頂点の数: usize) -> Self {
        let mut 辺list = Vec::new();
        let mut 索引 = 両端から辺を探す索引 {
            最後につないだ辺list: vec![None; 頂点の数],
            前につないだ辺list: Vec::new(),
        };
        for 面 in 面list {
            let 角list = 面.角list();
            for (添字, 角) in 角list.iter().enumerate() {
                let 辺 = メッシュの辺::from隣り合う2つの頂点(*角, 角list[(添字 + 1) % 角list.len()]);
                if 索引.find辺の番号(&辺list, &辺).is_none() {
                    索引.set辺の番号をつなぎ足す(辺の番号::from添字(辺list.len()), &辺);
                    辺list.push(辺);
                }
            }
        }
        Self { 辺list, 索引 }
    }

    /// @contract 指定した番号の辺を返す。前提: 番号がこのメッシュの辺の列の範囲内にある(`iter辺の番号と辺` から得た番号であれば満たす)。
    pub fn 辺(&self, 番号: 辺の番号) -> &メッシュの辺 {
        &self.辺list[番号.添字()]
    }

    pub fn iter辺の番号と辺(&self) -> impl Iterator<Item = (辺の番号, &メッシュの辺)> {
        self.辺list.iter().enumerate().map(|(添字, 辺)| (辺の番号::from添字(添字), 辺))
    }

    pub fn iter(&self) -> std::slice::Iter<'_, メッシュの辺> {
        self.辺list.iter()
    }

    pub fn len(&self) -> usize {
        self.辺list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.辺list.is_empty()
    }

    /// @explain 両端の2つの頂点を結ぶ辺の番号を返す。2つの頂点の順は問わない。結ぶ辺が無いか、2つが同じ頂点か、頂点がこのメッシュの範囲の外なら `None` を返す。ハッシュ表を使わず、辺の列を作るときに作った索引をたどる。
    pub(crate) fn find辺の番号(&self, 一方: 頂点の番号, 他方: 頂点の番号) -> Option<辺の番号> {
        if 一方 == 他方 {
            return None;
        }
        self.索引.find辺の番号(&self.辺list, &メッシュの辺::from隣り合う2つの頂点(一方, 他方))
    }
}

impl<'a> IntoIterator for &'a メッシュの辺List {
    type Item = &'a メッシュの辺;
    type IntoIter = std::slice::Iter<'a, メッシュの辺>;

    fn into_iter(self) -> Self::IntoIter {
        self.辺list.iter()
    }
}

impl 両端から辺を探す索引 {
    // @explain 辺の列にある辺のうち、渡した辺と同じ両端を持つ辺の番号。小さい方の端の頂点につないだ辺だけをたどる。
    fn find辺の番号(&self, 辺list: &[メッシュの辺], 辺: &メッシュの辺) -> Option<辺の番号> {
        let mut たどる辺 = *self.最後につないだ辺list.get(辺.小さい方の端().添字())?;
        while let Some(番号) = たどる辺 {
            if 辺list[番号.添字()] == *辺 {
                return Some(番号);
            }
            たどる辺 = self.前につないだ辺list[番号.添字()];
        }
        None
    }

    // @explain @contract 辺の列の末尾へ足す辺を、小さい方の端の頂点のつながりへつなぐ。どの順でつないでも、探す結果は同じである。前提: 番号は前につないだ辺の列の長さに等しい(辺の列と同じ順で足す)。
    fn set辺の番号をつなぎ足す(&mut self, 番号: 辺の番号, 辺: &メッシュの辺) {
        let 最後の辺 = &mut self.最後につないだ辺list[辺.小さい方の端().添字()];
        self.前につないだ辺list.push(最後の辺.replace(番号));
    }
}
