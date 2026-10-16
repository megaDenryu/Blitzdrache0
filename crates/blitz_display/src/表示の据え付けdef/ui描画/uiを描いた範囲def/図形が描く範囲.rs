//! 図形が描く範囲: egui がテッセレーションへ渡す前の、切り抜きの付いた形の並びを受け取り、形ごとに画素を描く論理座標の矩形の並びを返す計算。
//! 形ごとの範囲は、形の見た目の外接矩形(`visual_bounding_rect`)を切り抜きの矩形で切ったものである。形の並び(`Shape::Vec`)は、中の形ごとに求める。
//! 塗りの無い矩形は縁の帯だけを描くため、外接矩形でなく縁の帯の4つの矩形にする。シーンビューの欄を囲む縁の矩形が、中の3Dの絵の画素を全部UIとして覆わないためである。塗りも縁も無い矩形(地を塗らない区画)は、egui が外接矩形を空にするため範囲を持たない。
//! 縁の帯の太さは、縁の太さと影のぼかしの幅と角の丸みの最大の和にする。縁が矩形の内側・中央・外側のどれに描かれても、角の丸みで縁が内へ曲がっても、帯がその縁を覆うためである。

use egui::epaint::{ClippedShape, RectShape, Shape};
use egui::{Color32, Rect, pos2};

use super::super::論理座標の矩形;

/// 形の並びが画素を描く論理座標の矩形の並び。面積の無い矩形と、角の座標に非数を持つ矩形は、描く画素を決められないため除く。
pub(crate) fn 図形が描く論理座標の矩形(図形: &[ClippedShape]) -> Vec<論理座標の矩形> {
    let mut 積む先 = Vec::new();
    for 切り抜いた in 図形 {
        形の範囲を積む(&切り抜いた.shape, 切り抜いた.clip_rect, &mut 積む先);
    }
    積む先.into_iter().filter_map(|矩形| 論理座標の矩形::try_from_eguiの矩形(矩形).ok()).collect()
}

// 形の種類は egui が足しうる外部の列挙であるため、塗りの無い矩形と形の並びのほかは外接矩形で扱う。
fn 形の範囲を積む(形: &Shape, 切り抜き: Rect, 積む先: &mut Vec<Rect>) {
    match 形 {
        Shape::Vec(中の形) => 中の形.iter().for_each(|中| 形の範囲を積む(中, 切り抜き, 積む先)),
        Shape::Rect(矩形) if 塗りが無いか(矩形) => 縁の帯(矩形).into_iter().for_each(|帯| 切って積む(帯, 切り抜き, 積む先)),
        _ => 切って積む(形.visual_bounding_rect(), 切り抜き, 積む先),
    }
}

fn 塗りが無いか(矩形: &RectShape) -> bool {
    矩形.fill == Color32::TRANSPARENT && 矩形.brush.is_none()
}

// 外接矩形の上・下・左・右の帯。帯の太さが外接矩形の半分を超えるなら、外接矩形の全体を1つの帯にする。
fn 縁の帯(矩形: &RectShape) -> Vec<Rect> {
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

fn 切って積む(範囲: Rect, 切り抜き: Rect, 積む先: &mut Vec<Rect>) {
    let 切った = 範囲.intersect(切り抜き);
    if 切った.is_positive() {
        積む先.push(切った);
    }
}
