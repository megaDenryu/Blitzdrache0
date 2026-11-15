//! winit の寸法の受け渡し: winit が答える物理画素の位置と大きさを、SengenEgui の物理画素の型へ換える境界。
//! 物理画素の数を生の数から包むのは、この境界だけである。

use sengen_egui::{物理画素, 物理画素の位置, 物理画素の大きさ};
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
