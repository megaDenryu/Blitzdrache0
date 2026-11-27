//! 道路の中心線の標本: 道路の曲線を弧長で等しく区切った点の1つ。切土盛土・泥の焼き直し・散布の除外・道路のメッシュが、この標本listを使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

use super::曲線の点def::曲線の点;
use crate::チャンクの北西の角から測った水平の位置;

/// 道路の中心線の標本とは、道路の曲線の上の1点を、チャンクの北西の角から測った水平の位置と高さで表したもののことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 道路の中心線の標本 {
    水平の位置: チャンクの北西の角から測った水平の位置,
    高さ: 大域メートル,
}

impl M不変Data for 道路の中心線の標本 {}
impl MValueObject for 道路の中心線の標本 {}

impl 道路の中心線の標本 {
    pub(super) fn from曲線の点(点: 曲線の点) -> Self {
        Self {
            水平の位置: チャンクの北西の角から測った水平の位置::from東と南へ測った長さ(大域メートル::new(点.東()), 大域メートル::new(点.南())),
            高さ: 大域メートル::new(点.高さ()),
        }
    }

    /// 標本の水平の位置。
    pub fn 水平の位置(&self) -> チャンクの北西の角から測った水平の位置 {
        self.水平の位置
    }

    /// 標本の高さ。
    pub fn 高さ(&self) -> 大域メートル {
        self.高さ
    }
}
