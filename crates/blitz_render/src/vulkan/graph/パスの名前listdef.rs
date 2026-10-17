//! 1フレームのグラフが積んだパスの名前を、積んだ順に並べた値。
//!
//! 同じ名前の重複を畳まずに持つのは、この値が答えるのがパスの名前と順と回数の3つだからである。
//! パス別GPU時間の表は同じ名前の回を1つの区間へ合算するため、回数も順も答えない。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「性能の要求」1

/// パスの名前Listとは、レンダーグラフが1フレームに積んだパスの名前を、積んだ順に、同じ名前の重複も含めて並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct パスの名前List(Vec<&'static str>);

impl パスの名前List {
    pub(crate) fn from積んだ順の名前(名前の並び: impl Iterator<Item = &'static str>) -> Self {
        Self(名前の並び.collect())
    }

    /// 積んだ順の位置の範囲の名前を、同じ順で取り出した並び。前提: 範囲はこの並びの中にある。
    pub(crate) fn 範囲を取り出す(&self, 範囲: std::ops::Range<usize>) -> Self {
        let 長さ = self.0.len();
        Self(
            self.0
                .get(範囲.clone())
                .unwrap_or_else(|| panic!("範囲{範囲:?}が長さ{長さ}のパスの名前Listを外れた(区切りを積んだ位置から作る不変条件が破れた)"))
                .to_vec(),
        )
    }

    /// 並んだパスの数。同じ名前の重複も数える。
    pub(crate) fn パスの数(&self) -> usize {
        self.0.len()
    }

    /// 積んだ順に名前を1つずつ返す。
    pub fn iter名前(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.iter().copied()
    }
}
