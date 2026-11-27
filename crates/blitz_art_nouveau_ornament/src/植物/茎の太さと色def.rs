//! 茎の太さと色。

use blitz_design::M不変Data;

use super::{成長の割合, 茎の姿};
use crate::幾何::三次曲線;
use crate::色::色;

/// 茎の太さと色とは、1本の茎の根元の太さ・先の太さ・芯の色のことである。
#[derive(Debug, Clone, Copy)]
pub(super) struct 茎の太さと色 {
    根元の太さ: f64,
    先の太さ: f64,
    芯の色: 色,
}

impl M不変Data for 茎の太さと色 {}

impl 茎の太さと色 {
    /// 根元の太さ・先の太さ・芯の色から作る。
    pub(super) const fn from根元の太さと先の太さと芯の色(根元の太さ: f64, 先の太さ: f64, 芯の色: 色) -> Self {
        Self { 根元の太さ, 先の太さ, 芯の色 }
    }

    /// 伸びたときの茎の姿にする。根元の太さは伸びに応じて太くなる。
    pub(super) fn to茎の姿(&self, 奥行き: u32, 曲線: 三次曲線, 伸び: f64) -> 茎の姿 {
        let 太さ = self.根元の太さ * (0.55 + 0.45 * 伸び);
        茎の姿::from曲線と伸び(奥行き, 曲線, 成長の割合::from収めた値(伸び), 太さ, self.先の太さ, self.芯の色)
    }
}
