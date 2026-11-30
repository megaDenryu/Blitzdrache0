//! 切り抜きの付いた図形をたどり、メッシュは頂点番号と切り抜きを保ち、塗りのない矩形は枠線の帯に分ける。ほかの形は切り抜いた外接矩形で覆う。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use egui::epaint::{ClippedShape, Mesh, RectShape, Shape};
use egui::{Color32, Rect, pos2};

use super::super::論理座標の矩形;

/// 物理画素へ写す前の、1つの図形が切り抜きの内側で描く範囲。
#[derive(Clone, PartialEq)]
pub(in super::super) enum 図形が描く論理座標の範囲 {
    矩形(論理座標の矩形),
    メッシュ { メッシュ: Arc<Mesh>, 切り抜き: Rect },
}

impl M不変Data for 図形が描く論理座標の範囲 {}
impl MValueObject for 図形が描く論理座標の範囲 {}

pub(super) fn calc図形が描く範囲(図形: &[ClippedShape]) -> Vec<図形が描く論理座標の範囲> {
    let mut 範囲 = Vec::new();
    for 形 in 図形 {
        形が描く範囲を加える(&形.shape, 形.clip_rect, &mut 範囲);
    }
    範囲
}

fn 形が描く範囲を加える(形: &Shape, 切り抜き: Rect, 範囲: &mut Vec<図形が描く論理座標の範囲>) {
    let mut 矩形を加える = |矩形: Rect| {
        if let Some(矩形) = calc切り抜いた範囲(矩形, 切り抜き).and_then(|矩形| 論理座標の矩形::try_from_eguiの矩形(矩形).ok()) {
            範囲.push(図形が描く論理座標の範囲::矩形(矩形));
        }
    };
    match 形 {
        Shape::Vec(中の形) => {
            for 中 in 中の形 {
                形が描く範囲を加える(中, 切り抜き, 範囲);
            }
        }
        Shape::Mesh(メッシュ) => 範囲.push(図形が描く論理座標の範囲::メッシュ {
            メッシュ: Arc::clone(メッシュ), 切り抜き
        }),
        Shape::Rect(矩形) if 塗りが無いか(矩形) => calc枠線の矩形(矩形).into_iter().for_each(矩形を加える),
        _ => 矩形を加える(形.visual_bounding_rect()),
    }
}

fn 塗りが無いか(矩形: &RectShape) -> bool {
    矩形.fill == Color32::TRANSPARENT && 矩形.brush.is_none()
}

// 外接矩形の上・下・左・右の枠線。枠線の太さが外接矩形の半分を超えるなら、外接矩形の全体を1つの矩形にする。
fn calc枠線の矩形(矩形: &RectShape) -> Vec<Rect> {
    let 外 = 矩形.visual_bounding_rect();
    if !外.is_positive() {
        return Vec::new();
    }
    let 角の丸みの最大 = [矩形.corner_radius.nw, 矩形.corner_radius.ne, 矩形.corner_radius.sw, 矩形.corner_radius.se].into_iter().max().map_or(0.0, f32::from);
    let 内 = 外.shrink(矩形.stroke.width + 矩形.blur_width + 角の丸みの最大);
    if !内.is_positive() {
        return vec![外];
    }
    vec![
        Rect::from_min_max(外.min, pos2(外.max.x, 内.min.y)),
        Rect::from_min_max(pos2(外.min.x, 内.max.y), 外.max),
        Rect::from_min_max(pos2(外.min.x, 内.min.y), pos2(内.min.x, 内.max.y)),
        Rect::from_min_max(pos2(内.max.x, 内.min.y), pos2(外.max.x, 内.max.y)),
    ]
}

// 範囲を切り抜きの矩形で切る。面積が残らなければ `None` を返す。
fn calc切り抜いた範囲(範囲: Rect, 切り抜き: Rect) -> Option<Rect> {
    Some(範囲.intersect(切り抜き)).filter(Rect::is_positive)
}
