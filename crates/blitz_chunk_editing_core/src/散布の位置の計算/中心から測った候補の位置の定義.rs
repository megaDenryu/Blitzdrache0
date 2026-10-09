//! 中心から測った候補の位置: ポアソンディスクの候補の計算の途中で使う、チャンクの中心から測った倍精度の位置。
//! ブラウザ版の `ポアソンディスク候補生成.ts` と同じ座標で計算し、同じ丸めで同じ候補を得るために、北西の角から測る座標へは計算の後に移す。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル};

use crate::チャンクの北西の角から測った水平の位置;

/// 中心から測った候補の位置とは、散布の候補の位置を、チャンクの中心から東と南へ測った倍精度のメートルで表したもののことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 中心から測った候補の位置 {
    東: f64,
    南: f64,
}

impl M不変Data for 中心から測った候補の位置 {}
impl MValueObject for 中心から測った候補の位置 {}

impl 中心から測った候補の位置 {
    pub(crate) const fn 生成する(東: f64, 南: f64) -> Self {
        Self { 東, 南 }
    }

    pub(crate) fn 東(&self) -> f64 {
        self.東
    }

    pub(crate) fn 南(&self) -> f64 {
        self.南
    }

    // 一辺のチャンクの北西の角から測った位置へ移す。
    pub(crate) fn 北西の角から測った位置へ移す(&self, 一辺: メートル) -> チャンクの北西の角から測った水平の位置 {
        チャンクの北西の角から測った水平の位置::チャンク中心から測った長さから作る(大域メートル::生成する(self.東), 大域メートル::生成する(self.南), 一辺)
    }

    pub(crate) fn 距離(&self, 相手: Self) -> f64 {
        (self.東 - 相手.東).hypot(self.南 - 相手.南)
    }
}
