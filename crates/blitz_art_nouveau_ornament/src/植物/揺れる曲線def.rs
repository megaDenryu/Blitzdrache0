//! @explain 揺れる曲線。

use blitz_design::M不変Data;

use super::親の曲線;
use crate::幾何::{ずれ, 三次曲線};

/// @explain 揺れる曲線とは、1本の茎の揺れていない曲線・親の茎の上の付け根・揺れの係数のことである。揺れた曲線は、揺れの大きさを受けて毎回求める。
#[derive(Debug, Clone, Copy)]
pub(super) struct 揺れる曲線 {
    元: 三次曲線,
    付け根: f64,
    揺れ: f64,
}

impl M不変Data for 揺れる曲線 {}

impl 揺れる曲線 {
    pub(super) const fn from元と付け根と揺れ(元: 三次曲線, 付け根: f64, 揺れ: f64) -> Self {
        Self { 元, 付け根, 揺れ }
    }

    /// @explain 揺れていない曲線。
    pub(super) const fn 元(&self) -> &三次曲線 {
        &self.元
    }

    /// @explain 揺れた曲線。親の付け根の揺れた分だけ平行移動し、先端ほど大きく先端のずれだけ動かす。JS の `calc揺れた曲線` に当たる。
    pub(super) fn calc揺れた曲線(&self, 親: Option<&親の曲線>, 基準の揺れ: f64) -> 三次曲線 {
        let 平行移動 = match 親 {
            Some(親) => 親.calc付け根のずれ(self.付け根),
            None => ずれ::from成分(0.0, 0.0),
        };
        let 揺れ量 = 基準の揺れ * self.揺れ;
        self.元.with揺れを足した曲線(平行移動, ずれ::from成分(揺れ量, 揺れ量 * 0.35))
    }
}
