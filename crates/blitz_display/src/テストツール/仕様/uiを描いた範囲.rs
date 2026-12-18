//! @explain @see UIを描いた範囲が、形の描く画素を外向きに丸めて覆うことと、形ごとに切り抜きの中で描いた画素だけを覆うことを、egui の形を組んでテストする。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「6. 物理画素への変換とUIを描いた範囲」

use blitz_render::{ウインドウ寸法, 提示画像の中の物理画素の位置};
use egui::epaint::{RectShape, Shape};
use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::アプリのウインドウdef::{UIを描いた範囲, UIを描いた範囲の計算の有無, UIを描く画面, UI描画の変換器, 再描画の要求, 画面の応答};

struct 形を描く画面 {
    形: Vec<Shape>,
    切り抜き: Rect,
}

impl UIを描く画面 for 形を描く画面 {
    type 操作 = ();

    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        let 描く先 = コンテキスト.layer_painter(egui::LayerId::background()).with_clip_rect(self.切り抜き);
        for 形 in &self.形 {
            描く先.add(形.clone());
        }
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

// @explain 論理画素あたりの物理画素数を倍率にした入力。画面の寸法は論理画素で200×200とする。
fn 入力(倍率: f32) -> egui::RawInput {
    let mut 入力 = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0))),
        ..Default::default()
    };
    入力.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(倍率);
    入力
}

// @explain 形を描く画面を変換器に通し、宣言した境界で描画成果からUIを描いた範囲を取り出す。
fn 範囲を取り出す(形: Vec<Shape>, 切り抜き: Rect, 倍率: f32) -> Option<UIを描いた範囲> {
    let mut 変換器 = UI描画の変換器::new(egui::Context::default(), UIを描いた範囲の計算の有無::計算する);
    let mut 画面 = 形を描く画面 { 形, 切り抜き };
    let 成果 = 変換器.try_画面を描いて変換する(&mut 画面, 入力(倍率)).unwrap_or_else(|失敗| panic!("{失敗}"));
    成果.into_uiの描画出力(ウインドウ寸法::new(400, 400)).takeメインのuiを描いた範囲()
}

fn 塗った矩形(最小x: f32, 最小y: f32, 最大x: f32, 最大y: f32) -> Shape {
    Shape::Rect(RectShape::filled(Rect::from_min_max(pos2(最小x, 最小y), pos2(最大x, 最大y)), CornerRadius::ZERO, Color32::GRAY))
}

// @explain 半画素の見本1件。名前・辺の始まりと終わり・覆う画素の期待(横, 縦, 覆うか)の組を、名前の付いた型として束ねる。
type 半画素の見本 = (&'static str, f32, f32, &'static [(u32, u32, bool)]);

// @explain 見本の位置(横, 縦)が範囲に覆われるかを期待と比べ、違えば名前を失敗へ集める。
fn 覆いを検査する(名前: &str, 範囲: &Option<UIを描いた範囲>, 見本: &[(u32, u32, bool)], 失敗: &mut Vec<String>) {
    let Some(範囲) = 範囲 else {
        失敗.push(format!("{名前}: 範囲が無い"));
        return;
    };
    for &(横, 縦, 期待) in 見本 {
        let 位置 = 提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(横).縦の位置を置き換える(縦);
        if 範囲.含むか(位置) != 期待 {
            失敗.push(format!("{名前}: 画素({横}, {縦}) の覆いが {期待} と違う"));
        }
    }
}

/// @rejected @external 反証: 角を最も近い整数へ丸めると、egui が画素へ寄せて辺の外へ最大半画素動いた線と文字の画素(物理画素の39と60の列)が範囲から漏れ、UIの色の混じった画素を3Dの絵として比べる。
/// 反証: 半画素広げずに丸めると、egui が画素へ寄せて辺の外へ最大半画素動いた線と文字の画素がUIの範囲から漏れる(辺 10.0 の始まりが9でなく10、辺 20.0 の終わりが21でなく20になる)。終わり側を切り上げでなく最も近い整数へ丸めると、辺 20.6 は 21.1 になって22でなく21になり、ずれた画素が漏れる。
#[test]
fn uiを描いた範囲は形が描く画素を外向きに丸めて全部覆う() {
    let mut 失敗 = Vec::new();
    let 塗った範囲 = 範囲を取り出す(vec![塗った矩形(20.0, 20.0, 30.0, 25.0)], Rect::EVERYTHING, 2.0);
    覆いを検査する("A1 画素へ寄せて動いた辺の画素", &塗った範囲, &[(39, 39, true), (60, 50, true), (61, 40, false), (40, 51, false), (38, 40, false)], &mut 失敗);
    let 半画素の見本一覧: [半画素の見本; 4] = [
        ("A8 辺10.0と20.0", 10.0, 20.0, &[(8, 15, false), (9, 15, true), (20, 15, true), (21, 15, false)]),
        ("A8 辺10.7と20.2", 10.7, 20.2, &[(9, 15, false), (10, 15, true), (20, 15, true), (21, 15, false)]),
        ("A8 辺10.0と20.6", 10.0, 20.6, &[(8, 15, false), (9, 15, true), (21, 15, true), (22, 15, false)]),
        ("A8 辺0.2と20.0", 0.2, 20.0, &[(0, 15, true), (20, 15, true), (21, 15, false)]),
    ];
    for (名前, 最小x, 最大x, 見本) in 半画素の見本一覧 {
        覆いを検査する(名前, &範囲を取り出す(vec![塗った矩形(最小x, 10.0, 最大x, 20.0)], Rect::EVERYTHING, 1.0), 見本, &mut 失敗);
    }
    assert!(失敗.is_empty(), "{}", 失敗.join("\n"));
}

/// @rejected 反証: 縁だけの矩形を外接矩形で扱うと、シーンビューの欄を囲む縁が欄の中の画素を全部UIとして覆い、3Dの絵の画素を1つも比べられなくなる。
#[test]
fn uiを描いた範囲は形ごとに切り抜きの中で描いた画素だけを覆う() {
    let mut 失敗 = Vec::new();
    let 欄 = Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 90.0));
    let 縁 = Shape::Rect(RectShape::stroke(欄, CornerRadius::same(2), Stroke::new(1.0, Color32::WHITE), StrokeKind::Inside));
    覆いを検査する("A2 縁だけの矩形は枠線の矩形だけを覆う", &範囲を取り出す(vec![縁], Rect::EVERYTHING, 2.0), &[(20, 20, true), (120, 100, false)], &mut 失敗);
    let 空 = Shape::Rect(RectShape::filled(欄, CornerRadius::ZERO, Color32::TRANSPARENT));
    let 空の範囲 = 範囲を取り出す(vec![空], Rect::EVERYTHING, 2.0);
    if 空の範囲 != Some(UIを描いた範囲::default()) {
        失敗.push(format!("A3 塗りも縁も無い矩形は何も覆わない: {空の範囲:?}"));
    }
    let 形の集まり = Shape::Vec(vec![塗った矩形(0.0, 0.0, 50.0, 5.0), 塗った矩形(0.0, 60.0, 5.0, 70.0)]);
    let 切り抜き = Rect::from_min_max(pos2(0.0, 0.0), pos2(20.0, 100.0));
    覆いを検査する(
        "A4 切り抜きの外と図形の集まりの中",
        &範囲を取り出す(vec![形の集まり], 切り抜き, 2.0),
        &[(30, 2, true), (2, 130, true), (50, 2, false), (30, 60, false)],
        &mut 失敗,
    );
    assert!(失敗.is_empty(), "{}", 失敗.join("\n"));
}
