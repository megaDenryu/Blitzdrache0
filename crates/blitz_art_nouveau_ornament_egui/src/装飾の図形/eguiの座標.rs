//! @explain @see @external 装飾の核の座標を egui の座標へ写す工程。受け取るのは核の点とずれ(倍精度)で、返すのは egui の点とずれ(単精度)である。egui へ渡すときにだけ単精度にする(任務Aの設計の判断2)。
//! 核の点とずれは外のクレートの型でメソッドを足せないので、自由関数にする。

use blitz_art_nouveau_ornament::幾何::{ずれ, 点};
use egui::emath::Numeric;
use egui::{Pos2, Vec2};

pub(super) fn to_eguiの点(点: 点) -> Pos2 {
    Pos2::new(f32::from_f64(点.x()), f32::from_f64(点.y()))
}

pub(super) fn to_eguiのずれ(ずれ: ずれ) -> Vec2 {
    Vec2::new(f32::from_f64(ずれ.x()), f32::from_f64(ずれ.y()))
}
