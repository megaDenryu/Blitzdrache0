//! 経路の区間。

use blitz_design::{MValueObject, M不変Data};

use super::楕円の弧;
use crate::幾何::点;

/// 経路の区間とは、部分経路の今の点から次の点までをつなぐ1つの線か曲線のことである。
/// 点はどれも、区間を足した時点の変換の行列で写した後の座標で持つ。楕円の弧だけは、行列と元の値のまま持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 経路の区間 {
    /// 直線(Canvas の `lineTo`)。
    直線 {
        /// 直線の終わりの点。
        終点: 点,
    },
    /// 二次曲線(Canvas の `quadraticCurveTo`)。
    二次曲線 {
        /// 制御点。
        制御点: 点,
        /// 曲線の終わりの点。
        終点: 点,
    },
    /// 三次曲線(Canvas の `bezierCurveTo`)。
    三次曲線 {
        /// 始まりの側の制御点。
        制御点1: 点,
        /// 終わりの側の制御点。
        制御点2: 点,
        /// 曲線の終わりの点。
        終点: 点,
    },
    /// 楕円の弧(Canvas の `arc` と `ellipse`)。今の点から弧の始点までの直線は、別の直線の区間として前に置く。
    楕円の弧(楕円の弧),
}

impl M不変Data for 経路の区間 {}
impl MValueObject for 経路の区間 {}

impl 経路の区間 {
    /// 区間の終わりの点(写した後)。
    pub fn calc終点(&self) -> 点 {
        match self {
            Self::直線 { 終点 } | Self::二次曲線 { 終点, .. } | Self::三次曲線 { 終点, .. } => *終点,
            Self::楕円の弧(弧) => 弧.calc写した終点(),
        }
    }
}
