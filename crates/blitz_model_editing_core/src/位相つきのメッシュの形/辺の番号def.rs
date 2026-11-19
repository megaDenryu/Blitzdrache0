//! 辺の番号: メッシュの辺の並びの中の添字。

use blitz_design::{MValueObject, M不変Data};

/// 辺の番号とは、1つのメッシュの辺の並びの中の、0から数えた添字のことである。そのメッシュの中で描いたり、操作の入力の辺を指したりするためだけに使い、保存しない。別のメッシュの辺は指さない。
/// 作れるのはメッシュだけであり、メッシュの辺を順に取り出す口から読む。頂点の番号・面の番号とは別の型であり、取り違えを型が止める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 辺の番号(usize);

impl M不変Data for 辺の番号 {}
impl MValueObject for 辺の番号 {}

impl 辺の番号 {
    /// 並びの中の添字から辺の番号を作る。メッシュだけが使う。
    pub(crate) const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// 辺の番号を、並びの中の添字で読む。
    pub const fn 添字(&self) -> usize {
        self.0
    }
}
