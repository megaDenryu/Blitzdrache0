//! 基準値の試験が通す固定の画面と固定の入力。本番の画面(ゲームのタイトルと開発パネル)を本番と同じ型で描いた上に、本番の画面が持たないもの(eguiが管理する画像・利用者の番号で指す画像・スクロールで切り取る欄)を足す。
//! 入力は画面の矩形・倍率・時刻・予測した1描画の秒数・イベント列をすべて固定し、実時計もOSのフォント探索も使わない。

use blitz_appearance::露出倍率;
use blitz_game::ゲームの進行段階;

use super::super::UI描画の変換器の定義::{UIへ描く画面, UI描画の変換の成果, UI描画の変換器};
use super::super::game_screen::ゲーム画面の表示内容;
use super::super::overlay_content::画面へ重ねる内容;
use super::super::stats::開発UI統計;
use crate::cli::アニメーションのブレンド係数;

const 画面の論理寸法: egui::Vec2 = egui::vec2(800.0, 600.0);
const 画面の倍率: f32 = 1.25; // 物理画素への丸めを通すため、整数でない倍率にする
const 画像の一辺: usize = 4;

pub(super) struct 固定の画面 {
    露出: 露出倍率,
    ブレンド: アニメーションのブレンド係数,
    画像: Option<egui::TextureHandle>,
}

impl 固定の画面 {
    pub(super) fn 生成する(コンテキスト: &egui::Context) -> Self {
        let 画素: Vec<u8> = (0..画像の一辺 * 画像の一辺 * 4).map(|添字| u8::try_from(添字 * 7 % 256).unwrap()).collect();
        let 画像 = egui::ColorImage::from_rgba_unmultiplied([画像の一辺, 画像の一辺], &画素);
        Self {
            露出: 露出倍率::既定(),
            ブレンド: アニメーションのブレンド係数::既定(),
            画像: Some(コンテキスト.load_texture("固定の画像", 画像, egui::TextureOptions::NEAREST)),
        }
    }

    pub(super) fn 画像のeguiの識別子(&self) -> egui::TextureId {
        self.画像.as_ref().map(egui::TextureHandle::id).unwrap()
    }

    pub(super) fn 画像の一部を書き換える(&mut self) {
        let 書き換える画像 = egui::ColorImage::from_rgba_unmultiplied([2, 2], &[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128]);
        self.画像.as_mut().unwrap().set_partial([1, 1], 書き換える画像, egui::TextureOptions::NEAREST);
    }

    /// 画像を描かなくなり、手放した画像はeguiが次の描画の差分で削除する。
    pub(super) fn 画像を手放す(&mut self) {
        self.画像 = None;
    }

    pub(super) fn 描いて変換する(&mut self, 変換器: &mut UI描画の変換器, 描画の回: u32) -> UI描画の変換の成果 {
        変換器.画面を描いて変換する(self, || 固定の入力(描画の回)).unwrap().unwrap()
    }
}

impl UIへ描く画面 for 固定の画面 {
    fn 描くものが無いか(&self) -> bool {
        false
    }

    fn UIを描く(&mut self, コンテキスト: &egui::Context) {
        let 内容 = 画面へ重ねる内容 {
            開発パネルの統計: Some(開発UI統計 {
                パス別gpu時間: Vec::new(),
                フレーム時間ms: 16.5,
                検証件数: 2,
            }),
            ゲーム画面: Some(ゲーム画面の表示内容 {
                進行段階: ゲームの進行段階::タイトル表示中,
                到達済みの目的地数: 0,
                目的地の総数: 3,
            }),
            移動とカメラの計器: None,
        };
        内容.描く画面にする(true, &mut self.露出, &mut self.ブレンド).UIを描く(コンテキスト);
        画像の欄を描く(コンテキスト, self.画像.as_ref());
    }
}

fn 画像の欄を描く(コンテキスト: &egui::Context, 画像: Option<&egui::TextureHandle>) {
    egui::Area::new(egui::Id::new("固定の画面の画像の欄")).fixed_pos(egui::pos2(480.0, 360.0)).show(コンテキスト, |ui| {
        egui::ScrollArea::vertical().max_height(48.0).show(ui, |ui| {
            if let Some(画像) = 画像 {
                ui.image((画像.id(), egui::vec2(32.0, 32.0)));
            }
            ui.image((egui::TextureId::User(3), egui::vec2(16.0, 16.0)));
            for 行 in 0..6 {
                ui.label(format!("row {行}"));
            }
        });
    });
}

fn 固定の入力(描画の回: u32) -> egui::RawInput {
    let mut 入力 = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, 画面の論理寸法)),
        max_texture_side: Some(2048),
        time: Some(f64::from(描画の回) / 60.0),
        predicted_dt: 1.0 / 60.0,
        focused: true,
        events: vec![egui::Event::PointerMoved(egui::pos2(500.0, 380.0))],
        ..Default::default()
    };
    入力.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(画面の倍率);
    入力
}
