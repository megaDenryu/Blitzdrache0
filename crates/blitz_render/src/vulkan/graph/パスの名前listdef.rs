//! 1フレームのグラフが積んだパスの名前を、積んだ順に並べた値。
//!
//! 同じ名前の重複を畳まずに持つのは、この値が答えるのがパスの名前と順と回数の3つだからである。
//! パス別GPU時間の表は同じ名前の回を1つの区間へ合算するため、回数も順も答えない。
//! 参照: `_doc/設計/レンダラーと表示の据え付けのAPI.md`「性能の要求」1

/// パスの名前Listとは、レンダーグラフが1フレームに積んだパスの名前を、積んだ順に、同じ名前の重複も含めて並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct パスの名前List(Vec<&'static str>);

impl パスの名前List {
    pub(crate) fn from積んだ順の名前(名前の並び: impl Iterator<Item = &'static str>) -> Self {
        Self(名前の並び.collect())
    }

    /// 積んだ順に名前を1つずつ返す。
    pub fn iter名前(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.iter().copied()
    }
}
