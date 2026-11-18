//! winit の寸法の境界: winit が答える物理画素の位置と大きさと表示倍率を SengenEgui の型へ包み、物理画素の位置を winit へ戻す境界。
//! 物理画素の数と表示倍率を、生の数から包むのと生の数へ戻すのは、この境界だけである。

use sengen_egui::{拡大率, 物理画素, 物理画素の位置, 物理画素の大きさ};
use winit::dpi::{PhysicalPosition, PhysicalSize};

/// winit が答えた物理画素の位置を、物理画素の位置へ包む。
pub(super) fn to物理画素の位置(位置: PhysicalPosition<i32>) -> 物理画素の位置 {
    let 位置 = 位置.cast::<f32>();
    物理画素の位置::new(物理画素::from画素(位置.x), 物理画素::from画素(位置.y))
}

/// winit が答えた物理画素の大きさを、物理画素の大きさへ包む。
pub(super) fn to物理画素の大きさ(大きさ: PhysicalSize<u32>) -> 物理画素の大きさ {
    let 大きさ = 大きさ.cast::<f32>();
    物理画素の大きさ::new(物理画素::from画素(大きさ.width), 物理画素::from画素(大きさ.height))
}

/// 物理画素の位置を、winit へ渡す位置へ戻す。
pub(super) fn toウインドウの位置(位置: 物理画素の位置) -> PhysicalPosition<i32> {
    PhysicalPosition::new(位置.横.osへ渡す値(), 位置.縦.osへ渡す値()).cast::<i32>()
}

/// winit が答えた表示倍率を、拡大率へ包む。単精度の正の有限の値に収まらなければ None を返す。
pub(super) fn to拡大率(倍率: f64) -> Option<拡大率> {
    拡大率::生成する(blitz_math::try_to単精度の無次元量(倍率).ok()?).ok()
}
