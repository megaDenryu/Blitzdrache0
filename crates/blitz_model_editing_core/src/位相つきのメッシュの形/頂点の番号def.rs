//! 頂点の番号: メッシュの頂点の並びの中の位置。

use blitz_design::{MValueObject, M不変Data};

/// 頂点の番号とは、1つのメッシュの頂点の並びの中の、0から数えた位置のことである。そのメッシュの中で描くためだけに使い、保存しない。別のメッシュの頂点は指さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 頂点の番号(usize);

impl M不変Data for 頂点の番号 {}
impl MValueObject for 頂点の番号 {}

impl 頂点の番号 {
    /// 並びの中の位置から頂点の番号を作る。
    pub const fn from位置(位置: usize) -> Self {
        Self(位置)
    }

    /// 頂点の番号を、並びの中の位置で読む。
    pub const fn 位置(&self) -> usize {
        self.0
    }
}
