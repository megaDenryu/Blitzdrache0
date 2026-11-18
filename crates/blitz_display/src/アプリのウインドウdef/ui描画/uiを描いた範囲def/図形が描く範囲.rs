//! 図形が描く範囲: egui がテッセレーションへ渡す前の、切り抜きの付いた図形のListを受け取り、形ごとに画素を描く論理座標の矩形のListを返す計算。
//! 形ごとの範囲は、形の見た目の外接矩形(`visual_bounding_rect`)を切り抜きの矩形で切ったものである。複数の形の組(`Shape::Vec`)は、中の形ごとに求める。
//! 塗りの無い矩形は枠線の矩形だけを描くため、外接矩形でなく枠線の矩形の4つの矩形にする。シーンビューの欄を囲む縁の矩形が、中の3Dの絵の画素を全部UIとして覆わないためである。塗りも縁も無い矩形(地を塗らない区画)は、egui が外接矩形を空にするため範囲を持たない。
//! 枠線の矩形の太さは、縁の太さと影のぼかしの幅と角の丸みの最大の和にする。縁が矩形の内側・中央・外側のどれに描かれても、角の丸みで縁が内へ曲がっても、枠線の矩形がその縁を覆うためである。

use egui::epaint::{ClippedShape, RectShape, Shape};
use egui::{Color32, Rect, pos2};

use super::super::論理座標の矩形;

/// 図形のListが画素を描く論理座標の矩形のListを計算する。面積の無い矩形と、角の座標に非数を持つ矩形は、描く画素を決められないため除く。
pub(crate) fn calc図形が描く論理座標の矩形(図形: &[ClippedShape]) -> Vec<論理座標の矩形> {
    図形
        .iter()
        .flat_map(|切り抜いた| calc形が描く範囲(&切り抜いた.shape, 切り抜いた.clip_rect))
        .filter_map(|矩形| 論理座標の矩形::try_from_eguiの矩形(矩形).ok())
        .collect()
}

// 形の種類は egui が足しうる外部の列挙であるため、塗りの無い矩形と複数の形の組のほかは外接矩形で扱う。
fn calc形が描く範囲(形: &Shape, 切り抜き: Rect) -> Vec<Rect> {
    match 形 {
        Shape::Vec(中の形) => 中の形.iter().flat_map(|中| calc形が描く範囲(中, 切り抜き)).collect(),
        Shape::Rect(矩形) if 塗りが無いか(矩形) => calc枠線の矩形(矩形).into_iter().filter_map(|枠線| calc切り抜いた範囲(枠線, 切り抜き)).collect(),
        _ => calc切り抜いた範囲(形.visual_bounding_rect(), 切り抜き).into_iter().collect(),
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
