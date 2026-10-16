//! UIを描いた範囲の試験。塗った矩形と文字の範囲は画素を覆い、塗りの無い縁だけの矩形は縁の帯だけを覆って中を覆わず、塗りも縁も無い矩形は何も覆わず、切り抜きの外は覆わないことを、egui の形を直接組んで確かめる。
#![allow(clippy::unwrap_used)]

use blitz_render::{ウィンドウ寸法, 提示画像の中の物理画素の位置};
use egui::epaint::{ClippedShape, RectShape, Shape};
use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, pos2};

use super::super::点あたり画素数;
use super::{UIを描いた範囲, 図形が描く論理座標の矩形};

fn 範囲(形: Vec<Shape>, 切り抜き: Rect) -> UIを描いた範囲 {
    let 切り抜いた: Vec<ClippedShape> = 形.into_iter().map(|shape| ClippedShape { clip_rect: 切り抜き, shape }).collect();
    UIを描いた範囲::from論理座標の矩形(&図形が描く論理座標の矩形(&切り抜いた), 点あたり画素数::from_eguiの実行の倍率(2.0), ウィンドウ寸法::new(400, 400))
}

fn 位置(横: u32, 縦: u32) -> 提示画像の中の物理画素の位置 {
    提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(横).縦の位置を置き換える(縦)
}

fn 欄の矩形() -> Rect {
    Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 90.0))
}

#[test]
fn 塗った矩形は倍率で物理画素へ写した範囲を覆う() {
    let 塗った = Shape::Rect(RectShape::filled(Rect::from_min_max(pos2(20.0, 20.0), pos2(30.0, 25.0)), CornerRadius::ZERO, Color32::GRAY));
    let 範囲 = 範囲(vec![塗った], Rect::EVERYTHING);
    assert!(範囲.含むか(位置(40, 40)) && 範囲.含むか(位置(59, 49)));
    assert!(!範囲.含むか(位置(60, 40)) && !範囲.含むか(位置(40, 50)) && !範囲.含むか(位置(39, 40)));
}

/// 反証: 縁だけの矩形を外接矩形で扱うと、シーンビューの欄を囲む縁が欄の中の画素を全部UIとして覆い、3Dの絵の画素を1つも比べられなくなる。
#[test]
fn 塗りの無い縁だけの矩形は縁の帯だけを覆い中を覆わない() {
    let 縁 = Shape::Rect(RectShape::stroke(欄の矩形(), CornerRadius::same(2), Stroke::new(1.0, Color32::WHITE), StrokeKind::Inside));
    let 範囲 = 範囲(vec![縁], Rect::EVERYTHING);
    assert!(範囲.含むか(位置(20, 20)), "縁の画素を覆っていない");
    assert!(!範囲.含むか(位置(120, 100)), "縁の帯の内側の画素を覆った");
}

#[test]
fn 塗りも縁も無い矩形は何も覆わない() {
    let 空 = Shape::Rect(RectShape::filled(欄の矩形(), CornerRadius::ZERO, Color32::TRANSPARENT));
    assert_eq!(範囲(vec![空], Rect::EVERYTHING), UIを描いた範囲::default());
}

#[test]
fn 切り抜きの外と形の並びの中も形ごとに扱う() {
    let 塗った = |矩形| Shape::Rect(RectShape::filled(矩形, CornerRadius::ZERO, Color32::GRAY));
    let 並び = Shape::Vec(vec![塗った(Rect::from_min_max(pos2(0.0, 0.0), pos2(50.0, 5.0))), 塗った(Rect::from_min_max(pos2(0.0, 60.0), pos2(5.0, 70.0)))]);
    let 範囲 = 範囲(vec![並び], Rect::from_min_max(pos2(0.0, 0.0), pos2(20.0, 100.0)));
    assert!(範囲.含むか(位置(30, 2)) && 範囲.含むか(位置(2, 130)));
    assert!(!範囲.含むか(位置(50, 2)), "切り抜きの外を覆った");
    assert!(!範囲.含むか(位置(30, 60)), "2つの形の間を覆った");
}
