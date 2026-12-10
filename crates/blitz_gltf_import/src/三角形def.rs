//! 三角形: 形の材料の面。頂点の位置の列の中の添字を、面を外から見て反時計回りの順に3つ持つ。

use blitz_design::{MValueObject, M不変Data};

/// 三角形とは、形の材料の面1つのことであり、頂点の位置の列の中の添字3つを、面を外から見て反時計回りの順に持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 三角形([usize; 3]);

impl M不変Data for 三角形 {}
impl MValueObject for 三角形 {}

impl 三角形 {
    /// 3つの頂点の添字から作る。
    pub(crate) fn from頂点の添字(頂点の添字: [usize; 3]) -> Self {
        Self(頂点の添字)
    }

    /// 3つの頂点の添字。
    pub(crate) fn 頂点の添字(&self) -> [usize; 3] {
        self.0
    }
}
