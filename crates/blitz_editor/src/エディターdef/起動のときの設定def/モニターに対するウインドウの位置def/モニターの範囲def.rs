//! モニターの範囲: OS が答えたモニター1つの、仮想デスクトップ上の物理画素の範囲と、そのモニターの表示倍率。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{拡大率, 物理画素の位置};
use winit::monitor::MonitorHandle;

use super::winitの寸法の受け渡し::{to物理画素の位置, to物理画素の大きさ};
use super::物理画素の矩形def::物理画素の矩形;

/// モニターの範囲とは、モニター1つが仮想デスクトップの上で占める物理画素の矩形と、そのモニターの表示倍率の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct モニターの範囲 {
    範囲: 物理画素の矩形,
    倍率: 拡大率,
}

impl M不変Data for モニターの範囲 {}
impl MValueObject for モニターの範囲 {}

impl モニターの範囲 {
    /// OS が答えたモニターから作る。表示倍率が正の有限の値でなければ無い。
    pub(super) fn fromモニター(モニター: &MonitorHandle) -> Option<Self> {
        let 倍率 = 拡大率::生成する(blitz_math::try_to単精度の無次元量(モニター.scale_factor()).ok()?).ok()?;
        Some(Self { 範囲: 物理画素の矩形::new(to物理画素の位置(モニター.position()), to物理画素の大きさ(モニター.size())), 倍率 })
    }

    /// モニターが占める物理画素の矩形。
    pub(super) const fn 範囲(self) -> 物理画素の矩形 {
        self.範囲
    }

    /// モニターの左上の角の位置。
    pub(super) const fn 左上(self) -> 物理画素の位置 {
        self.範囲.左上()
    }

    /// モニターの表示倍率。
    pub(super) const fn 倍率(self) -> 拡大率 {
        self.倍率
    }

    /// 点がこのモニターの中にあるか。
    pub(super) fn 含むか(self, 点: 物理画素の位置) -> bool {
        self.範囲.含むか(点)
    }
}
