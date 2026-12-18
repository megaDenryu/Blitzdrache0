//! @explain @purpose 斜線の描き方: 押せない部品の地に重ねる、左下から右上へ上る斜線を描画先へ足す。切り替えの描き手と標準の役割の描き手が、同じ間隔と太さの斜線を描くために共有する。

use egui::{Color32, Pos2, Rect, Stroke};
use sengen_egui::eguiの図形;

const 斜線の間隔: f32 = 6.0;
const 斜線の太さ: f32 = 1.0;

/// @explain @contract 範囲の中の斜線を、描画先へ足す。範囲に面積が無ければ何も足さない。範囲は、呼び手が、丸めた角と輪郭の外へ線がはみ出さないよう内へ入れた矩形にする。
pub(super) fn 斜線を足す(描画先: &mut Vec<eguiの図形>, 範囲: Rect, 線の色: Color32) {
    let 斜線の引き方 = Stroke::new(斜線の太さ, 線の色);
    描画先.extend(calc斜線の両端list(範囲).into_iter().map(|両端| eguiの図形::line_segment(両端, 斜線の引き方)));
}

// @explain 範囲の中の、左下から右上へ上る斜線(x + y が一定の線)の両端の一覧。線は斜線の間隔ごとに引き、範囲の縁で切る。範囲に面積が無ければ空を返す。
fn calc斜線の両端list(範囲: Rect) -> Vec<[Pos2; 2]> {
    let mut 両端list = Vec::new();
    if 範囲.width() <= 0.0 || 範囲.height() <= 0.0 {
        return 両端list;
    }
    let 終わりの和 = 範囲.right() + 範囲.bottom();
    let mut 和 = 範囲.left() + 範囲.top() + 斜線の間隔;
    while 和 < 終わりの和 {
        let 左端のx = 範囲.left().max(和 - 範囲.bottom());
        let 右端のx = 範囲.right().min(和 - 範囲.top());
        両端list.push([Pos2::new(左端のx, 和 - 左端のx), Pos2::new(右端のx, 和 - 右端のx)]);
        和 += 斜線の間隔;
    }
    両端list
}
