//! 頂点の番号: メッシュの頂点の並びの中の添字。

use blitz_design::{MValueObject, M不変Data};

/// 頂点の番号とは、1つのメッシュの頂点の並びの中の、0から数えた添字のことである。そのメッシュの中で描くためだけに使い、保存しない。別のメッシュの頂点は指さない。
/// 作れるのはメッシュのビルダーだけであり、メッシュの面の角と辺の両端から読む。空間の座標である位置とは別の語である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 頂点の番号(usize);

impl M不変Data for 頂点の番号 {}
impl MValueObject for 頂点の番号 {}

impl 頂点の番号 {
    /// 並びの中の添字から頂点の番号を作る。メッシュのビルダーだけが使う。
    pub(super) const fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// 頂点の番号を、並びの中の添字で読む。
    pub const fn 添字(&self) -> usize {
        self.0
    }
}
