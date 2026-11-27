//! 二重線の輪郭。

use blitz_design::M不変Data;

use super::法線のならし::calcならした法線list;
use super::輪郭の区間def::{刻んだ点, 輪郭の区間};
use super::{二重線, 折れ線};
use crate::幾何::点;

const 直線の既定の刻み数: u32 = 4;

/// 二重線の輪郭とは、直線と三次曲線の区間を順につないで組み立てている途中の輪郭のことである。輪郭は画面の座標(y は下向き)で時計回りに組み立てる。
/// 内の線は外の線を平行に寄せただけなので、曲がりの半径が間隔より小さい所では内の線が折り返す。形の側で角を間隔より大きく丸める。
/// 区間を足すたびに新しい値を返し、`to閉じた二重線` か `to開いた二重線` で二重線にする。
#[derive(Debug, Clone)]
pub struct 二重線の輪郭 {
    今の点: 点,
    区間list: Vec<輪郭の区間>,
}

impl M不変Data for 二重線の輪郭 {}

impl 二重線の輪郭 {
    /// 始点から始まる、区間がまだ無い輪郭を作る。
    pub fn from始点(始点: 点) -> Self {
        Self { 今の点: 始点, 区間list: Vec::new() }
    }

    /// 今の点から終点へ、4点に刻む直線の区間を足した輪郭。
    #[must_use]
    pub fn with直線(self, 終点: 点) -> Self {
        self.with刻み付きの直線(終点, 直線の既定の刻み数)
    }

    /// 今の点から終点へ、刻み数の点に刻む直線の区間を足した輪郭。
    #[must_use]
    pub fn with刻み付きの直線(mut self, 終点: 点, 刻み数: u32) -> Self {
        self.区間list.push(輪郭の区間::直線 { 始点: self.今の点, 終点, 刻み数 });
        self.今の点 = 終点;
        self
    }

    /// 今の点から終点へ、刻み数の点に刻む三次曲線の区間を足した輪郭。
    #[must_use]
    pub fn with曲線(mut self, 制御点1: 点, 制御点2: 点, 終点: 点, 刻み数: u32) -> Self {
        self.区間list.push(輪郭の区間::曲線 {
            始点: self.今の点,
            制御点1,
            制御点2,
            終点,
            刻み数,
        });
        self.今の点 = 終点;
        self
    }

    /// 外の線と内の線を、どちらも閉じた折れ線にした二重線。内の線は、外の線を法線に沿って間隔だけ寄せる。
    pub fn to閉じた二重線(&self, 間隔: f64) -> 二重線 {
        self.to二重線(間隔, true)
    }

    /// 外の線と内の線を、どちらも両端を閉じない折れ線にした二重線。
    pub fn to開いた二重線(&self, 間隔: f64) -> 二重線 {
        self.to二重線(間隔, false)
    }

    fn to二重線(&self, 間隔: f64, 閉じるか: bool) -> 二重線 {
        let 刻んだ点list = self.calc刻んだ点list();
        let 法線list = calcならした法線list(&刻んだ点list);
        let 外の点list: Vec<点> = 刻んだ点list.iter().map(|刻んだ点| 刻んだ点.位置).collect();
        let 内の点list: Vec<点> = 外の点list.iter().zip(&法線list).map(|(点, 法線)| 点::from座標(点.x() + 法線.x() * 間隔, 点.y() + 法線.y() * 間隔)).collect();
        二重線::from外の線と内の線(折れ線::from点list(外の点list, 閉じるか), 折れ線::from点list(内の点list, 閉じるか))
    }

    fn calc刻んだ点list(&self) -> Vec<刻んだ点> {
        self.区間list.iter().enumerate().flat_map(|(番号, 区間)| 区間.calc刻んだ点list(番号 == 0)).collect()
    }
}
