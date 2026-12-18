//! @explain 親の曲線。

use blitz_design::M不変Data;

use crate::幾何::{ずれ, 三次曲線};

/// @explain @purpose 親の曲線とは、親の茎の元の曲線と揺れた曲線の組のことである。子の茎の付け根が、親と一緒に揺れるために使う。
#[derive(Debug, Clone, Copy)]
pub(super) struct 親の曲線 {
    元: 三次曲線,
    揺れた: 三次曲線,
}

impl M不変Data for 親の曲線 {}

impl 親の曲線 {
    pub(super) const fn from元と揺れた(元: 三次曲線, 揺れた: 三次曲線) -> Self {
        Self { 元, 揺れた }
    }

    /// @explain 親の上の位置(0〜1)の点が、揺れて動いたずれ。
    pub(super) fn calc付け根のずれ(&self, 位置: f64) -> ずれ {
        self.揺れた.calc点(位置) - self.元.calc点(位置)
    }
}
