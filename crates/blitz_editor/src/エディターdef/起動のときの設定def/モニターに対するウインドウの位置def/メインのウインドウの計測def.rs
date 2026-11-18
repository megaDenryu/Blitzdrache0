//! メインのウインドウの計測: メインのウインドウから読む、表示倍率と枠の余白。
//! メインでないウインドウは、まだ開いていないため、位置を測った倍率が無い保存値の倍率と、OS が付ける枠(タイトルバーと縁)の余白を、メインのウインドウの値で見込む。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{拡大率, 物理画素の大きさ, 物理画素の矩形, 縦横の論理画素};
use winit::dpi::PhysicalSize;

use super::winitの寸法の境界::{to拡大率, to物理画素の大きさ};

/// メインのウインドウの計測とは、メインのウインドウの表示倍率と、その倍率で論理画素に直した枠の余白(外側と中の大きさの差)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct メインのウインドウの計測 {
    倍率: 拡大率,
    枠の余白: 縦横の論理画素,
}

impl M不変Data for メインのウインドウの計測 {}
impl MValueObject for メインのウインドウの計測 {}

impl メインのウインドウの計測 {
    /// winit が答えた表示倍率と、外側と中の大きさから作る。表示倍率が正の有限の値でなければ None を返す。
    pub(super) fn fromウインドウの値(倍率: f64, 外側の大きさ: PhysicalSize<u32>, 中の大きさ: PhysicalSize<u32>) -> Option<Self> {
        let 倍率 = to拡大率(倍率)?;
        let 余白: 物理画素の大きさ = 物理画素の矩形::calc枠の余白(to物理画素の大きさ(外側の大きさ), to物理画素の大きさ(中の大きさ));
        Some(Self {
            倍率, 枠の余白: 余白.論理画素の大きさ(倍率)
        })
    }

    /// メインのウインドウの表示倍率。
    pub(super) const fn 倍率(self) -> 拡大率 {
        self.倍率
    }

    /// 論理画素で測った枠の余白。
    pub(super) const fn 枠の余白(self) -> 縦横の論理画素 {
        self.枠の余白
    }
}
