//! 切り替えの描き手: 切り替えと選び肢のボタン(`装飾を上書きした選択ボタンKind` で組むボタン)の地と輪郭を、入れてある・切ってある・押せないの3つの形で描く部品の描き手。どちらの画面のデザインでも同じ形で描き、色はそのデザインのテーマ(材料の egui の見た目)から取る。
//! 入れてあるは強調色の塗りと濃い輪郭と、下辺の内側の中央に引く短い太線の印、切ってあるは入力欄の面の地(テーマのいちばん明るいか暗い地)と文字の色の輪郭、押せないは淡い地に斜線を重ねる。入れてあって押せないときは、強調色を薄めた塗りに斜線と印を重ね、入れてあることを塗りと印で残す。印は文字でなく線で描くので、文字の幅も余白も変えず、入れ切りでボタンの幅が変わらない。
//! 標準のデザインは画面全体に描き手を当てず、選んでいない選択ボタンが枠の無い字だけになる(SengenEgui の選択ボタンは、選んでいない間の面と枠をポインタが乗ったときだけ描く)。この描き手をボタンに直接当てると、どちらのデザインでも切ってあるボタンに地と輪郭が付き、押せる部品と分かる。
//! 参照: `_doc/設計/ミュシャ風の部品とお知らせと留めたインスペクターの実装の設計.md` の判断 D1、#592 の6 の案 A の画像。

use egui::{Color32, Pos2, Rect, Stroke, StrokeKind};
use sengen_egui::{eguiの図形, 部品の描き手, 部品の状態, 部品を描く材料};

const 角の半径の上限: f32 = 8.0; // 文字との横の余白が4論理画素のボタンでも、角の丸みが文字に掛からない大きさ
const 輪郭の太さ: f32 = 1.2;
const 入力中の輪郭の太さ: f32 = 2.0;
const 斜線の間隔: f32 = 6.0;
const 斜線の太さ: f32 = 1.0;
const 押せないときの輪郭の濃さ: f32 = 0.6;
const 入れてあって押せないときの塗りの濃さ: f32 = 0.55;
const 印の太さ: f32 = 2.0;
const 印の長さの割合: f32 = 0.4; // ボタンの幅に対する、印の線の長さ
const 印の長さの上限: f32 = 16.0;
const 印と下辺の間: f32 = 2.5; // 輪郭の内側の縁から、印の線の中心までの間

// 切り替えの描き手とは、切り替えと選び肢のボタンの地と輪郭を、入れてある・切ってある・押せないの3つの形で描く部品の描き手のことである。状態を持たず、色は描くたびに材料の見た目から取る。
// 設計解釈マーカーを付けない。フィールドを持たない、部品の描き手という振る舞いの型であり、データではない。
pub(crate) struct 切り替えの描き手;

impl 部品の描き手 for 切り替えの描き手 {
    fn 地と輪郭を描く(&self, 材料: &部品を描く材料<'_>, 描画先: &mut Vec<eguiの図形>) {
        let 矩形 = 材料.矩形().eguiへ渡す値();
        let 見た目 = 材料.見た目();
        let 状態 = 材料.状態();
        let 角の半径 = 角の半径の上限.min(矩形.height() / 2.0);
        描画先.push(eguiの図形::rect_filled(矩形, 角の半径, calc塗りの色(状態, 見た目)));
        if 状態.使えないか() {
            let 斜線の引き方 = Stroke::new(斜線の太さ, calc押せないときの線の色(見た目));
            描画先.extend(calc斜線の両端list(斜線を引く範囲(矩形, 角の半径)).into_iter().map(|両端| eguiの図形::line_segment(両端, 斜線の引き方)));
        }
        if 状態.選ばれているか() {
            描画先.push(eguiの図形::line_segment(calc印の両端(矩形), Stroke::new(印の太さ, calc輪郭(状態, 見た目).color)));
        }
        描画先.push(eguiの図形::rect_stroke(矩形, 角の半径, calc輪郭(状態, 見た目), StrokeKind::Inside));
    }
}

// 状態ごとの塗り。押せないが入れてあるときは、強調色を薄めて入れてあることを残す。
fn calc塗りの色(状態: 部品の状態, 見た目: &egui::Visuals) -> Color32 {
    match (状態.選ばれているか(), 状態.使えないか()) {
        (true, false) => 見た目.selection.bg_fill,
        (true, true) => 見た目.selection.bg_fill.gamma_multiply(入れてあって押せないときの塗りの濃さ),
        (false, true) => 見た目.widgets.noninteractive.weak_bg_fill,
        (false, false) if 状態.押しているか() => 見た目.widgets.active.weak_bg_fill,
        (false, false) if 状態.乗っているか() => 見た目.widgets.hovered.weak_bg_fill,
        (false, false) => 見た目.extreme_bg_color,
    }
}

// 状態ごとの輪郭。入れてあるときと入力中は濃く、押せないときは淡い灰にする。
fn calc輪郭(状態: 部品の状態, 見た目: &egui::Visuals) -> Stroke {
    if 状態.使えないか() {
        return Stroke::new(輪郭の太さ, calc押せないときの線の色(見た目));
    }
    let 太さ = if 状態.入力中か() { 入力中の輪郭の太さ } else { 輪郭の太さ };
    Stroke::new(太さ, 見た目.strong_text_color())
}

fn calc押せないときの線の色(見た目: &egui::Visuals) -> Color32 {
    見た目.widgets.noninteractive.fg_stroke.color.gamma_multiply(押せないときの輪郭の濃さ)
}

// 入れてあることを示す印の線の両端。ボタンの下辺の内側に、中央を揃えて水平に引く。
fn calc印の両端(矩形: Rect) -> [Pos2; 2] {
    let 長さ = (矩形.width() * 印の長さの割合).min(印の長さの上限);
    let 高さ = 矩形.bottom() - 輪郭の太さ - 印と下辺の間;
    [Pos2::new(矩形.center().x - 長さ / 2.0, 高さ), Pos2::new(矩形.center().x + 長さ / 2.0, 高さ)]
}

// 斜線を引く範囲。丸めた両端の外へ線がはみ出さないよう、左右を角の半径だけ、上下を輪郭の太さだけ内へ入れる。
fn 斜線を引く範囲(矩形: Rect, 角の半径: f32) -> Rect {
    Rect::from_min_max(Pos2::new(矩形.left() + 角の半径, 矩形.top() + 輪郭の太さ), Pos2::new(矩形.right() - 角の半径, 矩形.bottom() - 輪郭の太さ))
}

// 範囲の中の、左下から右上へ上る斜線(x + y が一定の線)の両端の一覧。線は斜線の間隔ごとに引き、範囲の縁で切る。範囲に面積が無ければ空を返す。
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
