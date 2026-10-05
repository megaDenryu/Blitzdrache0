//! 変換器だけの試験が描く文字とスライダー。この画面は、ゲームのタイトル(`game_screen`)と開発パネル(`panel`)が固定の値で描くものと同じ文字・配置・値を、ゲームの型も起動引数の型も使わずに描く。
//! 同じものを描くのは、表示の据え付けを切り出す前に取った基準値をそのまま使うためである。本番の画面を変えたときは、この画面も同じに直さないと、アプリの側の`ゲーム画面の変換の基準値の試験`との一致が崩れる。

use super::super::super::{UIへ描く画面, 再描画の要求, 画面の応答};

pub(super) struct 固定の文字とスライダー {
    左のスライダー値: f32,
    右のスライダー値: f32,
}

impl 固定の文字とスライダー {
    pub(super) fn 生成する() -> Self {
        Self {
            左のスライダー値: 1.0, 右のスライダー値: 0.0
        }
    }
}

impl UIへ描く画面 for 固定の文字とスライダー {
    type 操作 = ();
    fn uiを描く(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        固定の文字を描く(コンテキスト);
        egui::Window::new("Blitzdrache0 dev").resizable(false).show(コンテキスト, |ui| {
            ui.label("frame interval: 16.500 ms (vsync待ち込み。60Hzなら約16.7msが正常)");
            ui.label("GPU合計: 0.0000 ms");
            ui.label("validation issues: 2");
            ui.separator();
            ui.add(egui::Slider::new(&mut self.左のスライダー値, 0.25..=4.0).logarithmic(true).text("exposure"));
            ui.add(egui::Slider::new(&mut self.右のスライダー値, 0.0..=1.0).text("blend"));
            ui.separator();
            ui.label("GPU time per pass (moving average):");
            ui.label("  (not available on this device)");
        });
        画面の応答::生成する(Vec::new(), 再描画の要求::要求なし)
    }
}

fn 固定の文字を描く(コンテキスト: &egui::Context) {
    let 色 = egui::Color32::from_rgb(245, 245, 240);
    egui::Area::new(egui::Id::new("キツネの場所巡りのタイトル")).anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)).show(コンテキスト, |ui| {
        egui::Frame::NONE.fill(egui::Color32::from_black_alpha(170)).inner_margin(28.0).corner_radius(8.0).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("キツネの場所巡り").size(44.0).color(色).strong());
                ui.add_space(16.0);
                ui.label(egui::RichText::new("Enterではじめる").size(20.0).color(色));
                ui.label(egui::RichText::new("Escで終了").size(20.0).color(色));
                ui.add_space(12.0);
                ui.label(egui::RichText::new("矢印キーで歩き、橙色の柱をすべて訪ねる").size(20.0).color(色));
            });
        });
    });
}
