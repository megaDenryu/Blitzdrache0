//! @purpose @see 計算すると決めた変換器だけが、UIの描画出力にその実行の範囲を載せることを、egui に矩形を描かせてテストする。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「6. 物理画素への変換とUIを描いた範囲」
#![allow(clippy::unwrap_used)]

use blitz_render::{ウインドウ寸法, 提示画像の中の物理画素の位置};
use egui::{Color32, CornerRadius, Rect, pos2, vec2};

use super::super::{UIを描く画面, UI描画の変換器, 再描画の要求, 画面の応答};
use super::{UIを描いた範囲, UIを描いた範囲の計算の有無};

fn 位置(横: u32, 縦: u32) -> 提示画像の中の物理画素の位置 {
    提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(横).縦の位置を置き換える(縦)
}

/// @explain 論理座標 (20, 20) から (30, 25) の矩形を塗る画面。
struct 塗った矩形を描く画面;

impl UIを描く画面 for 塗った矩形を描く画面 {
    type 操作 = ();

    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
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
    成果.into_uiの描画出力(ウインドウ寸法::new(200, 200)).takeメインのuiを描いた範囲()
}

/// @purpose @explain 反証: 変換器が計算した範囲を描画成果へ渡す配線を省くと、検査する側がUIの画素を3Dの絵として比べる。計算しない変換器は、描画ごとの走査と確保をしないため範囲を持たない。
#[test]
fn 計算すると決めた変換器だけがその実行の範囲を描画成果に載せる() {
    let 範囲 = 変換器が描画成果に載せた範囲(UIを描いた範囲の計算の有無::計算する).unwrap_or_else(|| panic!("計算する変換器の描画成果が範囲を持たない"));
    assert!(範囲.含むか(位置(25, 22)), "塗った矩形の画素を覆っていない");
    assert!(!範囲.含むか(位置(100, 100)), "塗っていない画素を覆った");
    assert_eq!(変換器が描画成果に載せた範囲(UIを描いた範囲の計算の有無::計算しない), None);
}
