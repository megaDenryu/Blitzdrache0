//! UIを描いた範囲のテスト。塗った矩形は egui が画素へ寄せて動いた辺の画素を含めて外向きに丸めた画素を覆い、塗りの無い縁だけの矩形は縁の帯だけを覆って中を覆わず、塗りも縁も無い矩形は何も覆わず、切り抜きの外は覆わないことを、egui の形を直接組んで確かめる。
//! あわせて、計算すると決めた変換器だけが、UIの描画成果にその実行の範囲を載せることを確かめる。
#![allow(clippy::unwrap_used)]

use blitz_render::{ウィンドウ寸法, 提示画像の中の物理画素の位置};
use egui::epaint::{ClippedShape, RectShape, Shape};
use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, pos2, vec2};

use super::super::{UIへ描く画面, UI描画の変換器, 再描画の要求, 点あたり画素数, 画面の応答};
use super::図形が描く範囲::calc図形が描く論理座標の矩形;
use super::{UIを描いた範囲, UIを描いた範囲の計算の有無};

fn 範囲(形: Vec<Shape>, 切り抜き: Rect) -> UIを描いた範囲 {
    let 切り抜いた: Vec<ClippedShape> = 形.into_iter().map(|shape| ClippedShape { clip_rect: 切り抜き, shape }).collect();
    UIを描いた範囲::from論理座標の矩形の並び(&calc図形が描く論理座標の矩形(&切り抜いた), 点あたり画素数::from_eguiの実行の倍率(2.0), ウィンドウ寸法::new(400, 400))
}

fn 位置(横: u32, 縦: u32) -> 提示画像の中の物理画素の位置 {
    提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(横).縦の位置を置き換える(縦)
}

fn 欄の矩形() -> Rect {
    Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 90.0))
}

/// 反証: 角を最も近い整数へ丸めると、egui が画素へ寄せて辺の外へ最大半画素動いた線と文字の画素(物理画素の39と60の列)が範囲から漏れ、UIの色の混じった画素を3Dの絵として比べる。
#[test]
fn 塗った矩形は画素へ寄せて動いた辺の画素を含めて外向きに丸めた範囲を覆う() {
    let 塗った = Shape::Rect(RectShape::filled(Rect::from_min_max(pos2(20.0, 20.0), pos2(30.0, 25.0)), CornerRadius::ZERO, Color32::GRAY));
    let 範囲 = 範囲(vec![塗った], Rect::EVERYTHING);
    assert!(範囲.含むか(位置(39, 39)) && 範囲.含むか(位置(60, 50)), "画素へ寄せて動いた辺の画素を覆っていない");
    assert!(!範囲.含むか(位置(61, 40)) && !範囲.含むか(位置(40, 51)) && !範囲.含むか(位置(38, 40)));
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

/// 論理座標 (20, 20) から (30, 25) の矩形を塗る画面。
struct 塗った矩形を描く画面;

impl UIへ描く画面 for 塗った矩形を描く画面 {
    type 操作 = ();

    fn uiを描く(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        コンテキスト
            .layer_painter(egui::LayerId::background())
            .rect_filled(Rect::from_min_max(pos2(20.0, 20.0), pos2(30.0, 25.0)), CornerRadius::ZERO, Color32::GRAY);
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

fn 変換器が描画成果に載せた範囲(計算: UIを描いた範囲の計算の有無) -> Option<UIを描いた範囲> {
    let mut 変換器 = UI描画の変換器::new(egui::Context::default(), 計算);
    let 入力 = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0))),
        ..Default::default()
    };
    let 成果 = 変換器.try_画面を描いて変換する(&mut 塗った矩形を描く画面, 入力).unwrap_or_else(|失敗| panic!("{失敗}"));
    成果.into_uiの描画成果(ウィンドウ寸法::new(200, 200)).メインのuiを描いた範囲を引き取る()
}

/// 反証: 変換器が計算した範囲を描画成果へ写す配線を落とすと、確かめる側がUIの画素を3Dの絵として比べる。計算しない変換器は、描画ごとの走査と確保をしないため範囲を持たない。
#[test]
fn 計算すると決めた変換器だけがその実行の範囲を描画成果に載せる() {
    let 範囲 = 変換器が描画成果に載せた範囲(UIを描いた範囲の計算の有無::計算する).unwrap_or_else(|| panic!("計算する変換器の描画成果が範囲を持たない"));
    assert!(範囲.含むか(位置(25, 22)), "塗った矩形の画素を覆っていない");
    assert!(!範囲.含むか(位置(100, 100)), "塗っていない画素を覆った");
    assert_eq!(変換器が描画成果に載せた範囲(UIを描いた範囲の計算の有無::計算しない), None);
}
