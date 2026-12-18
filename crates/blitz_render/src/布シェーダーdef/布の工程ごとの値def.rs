//! @explain 布の工程ごとの値に1つの値を持つ入れ物。シェーダーの組とパイプラインの組が、工程との対応をこの型で持つ。

use super::布の工程def::{工程の数, 布の工程};

/// @explain 布の工程ごとの値に1つの値を持つ入れ物。値は`布の工程::全部`の並びで持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 布の工程ごとの値<T> {
    値一覧: [T; 工程の数],
}

impl<T> 布の工程ごとの値<T> {
    /// @explain 工程ごとの値を`布の工程::全部`の並びで1つずつ作る。途中で失敗したら、それより後の工程の値は作らない。
    pub fn try_from各工程<E>(作る: impl FnMut(布の工程) -> Result<T, E>) -> Result<Self, E> {
        let 作った値: Vec<T> = 布の工程::全部.into_iter().map(作る).collect::<Result<_, E>>()?;
        match <[T; 工程の数]>::try_from(作った値) {
            Ok(値一覧) => Ok(Self { 値一覧 }),
            Err(_) => panic!("布の工程::全部 の工程の数だけ値を作ったのに、工程の数の配列にならなかった"),
        }
    }

    pub fn 工程の(&self, 工程: 布の工程) -> &T {
        &self.値一覧[工程.添字()]
    }

    /// @explain 値を`布の工程::全部`の並びで順に渡す。
    pub fn iter各工程(&self) -> impl Iterator<Item = &T> {
        self.値一覧.iter()
    }
}
