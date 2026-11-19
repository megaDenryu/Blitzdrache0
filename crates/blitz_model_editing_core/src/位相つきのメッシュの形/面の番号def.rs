//! 面の番号: メッシュの面の並びの中の添字。

use blitz_design::{MValueObject, M不変Data};

/// 面の番号とは、1つのメッシュの面の並びの中の、0から数えた添字のことである。そのメッシュの中で描いたり、操作の入力の面を指したりするためだけに使い、保存しない。別のメッシュの面は指さない。
/// 作れるのはメッシュだけであり、メッシュの面を順に取り出す口から読む。頂点の番号・辺の番号とは別の型であり、取り違えを型が止める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 面の番号(usize);

impl M不変Data for 面の番号 {}
impl MValueObject for 面の番号 {}

impl 面の番号 {
    /// 並びの中の添字から面の番号を作る。メッシュだけが使う。
    pub(crate) const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// 面の番号を、並びの中の添字で読む。
    pub const fn 添字(&self) -> usize {
        self.0
    }
}
