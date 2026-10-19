//! 固定の画像を1枚だけ描くテスト用の画面と、その画面を変換器へ通す固定の入力。
//! 入力は画面の矩形・倍率・時刻・予測した1描画の秒数・イベント列をすべて固定し、実時計もOSのフォント探索も使わない。

use super::super::super::{UIへ描く画面, UI描画の変換の成果, UI描画の変換器, 再描画の要求, 画面の応答};

const 画面の論理寸法: egui::Vec2 = egui::vec2(800.0, 600.0);
const 画面の倍率: f32 = 1.25; // 物理画素への丸めを通すため、整数でない倍率にする
const 画像の一辺: usize = 4;

/// 固定の画像を登録し、部分更新と手放しをテストから操作できる画面。
pub(super) struct 固定の画面 {
    画像: Option<egui::TextureHandle>,
}

impl 固定の画面 {
    /// 固定の画像を登録して保持する。
    pub(super) fn 生成する(コンテキスト: &egui::Context) -> Self {
        let 画素: Vec<u8> = (0..画像の一辺 * 画像の一辺 * 4).map(|添字| u8::try_from(添字 * 7 % 256).unwrap_or_else(|_| panic!("固定画像の画素がu8を超えた"))).collect();
        let 画像 = egui::ColorImage::from_rgba_unmultiplied([画像の一辺, 画像の一辺], &画素);
        Self {
            画像: Some(コンテキスト.load_texture("固定の画像", 画像, egui::TextureOptions::NEAREST)),
        }
    }

    /// 固定画像のeguiの識別子を返す。
    pub(super) fn 画像のeguiの識別子(&self) -> egui::TextureId {
        self.画像.as_ref().map(egui::TextureHandle::id).unwrap_or_else(|| panic!("固定画像を手放した後に識別子を求めた"))
    }

    /// 固定画像の一部の画素を書き換える。
    pub(super) fn 画像の一部を書き換える(&mut self) {
        let 書き換える画像 = egui::ColorImage::from_rgba_unmultiplied([2, 2], &[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128]);
        self.画像
            .as_mut()
            .unwrap_or_else(|| panic!("固定画像を手放した後に部分更新を求めた"))
            .set_partial([1, 1], 書き換える画像, egui::TextureOptions::NEAREST);
    }

    /// 次の描画で削除を観測できるよう固定画像を手放す。eguiは、手放した画像を次の描画の差分で削除する。
    pub(super) fn 画像を手放す(&mut self) {
        self.画像 = None;
    }

    /// 通し番号から固定の時刻を作り、本番の変換器へ通す。
    pub(super) fn 描いて変換する(&mut self, 変換器: &mut UI描画の変換器, 描画の通し番号: u32) -> UI描画の変換の成果<()> {
        変換器.try_画面を描いて変換する(self, 固定の入力(描画の通し番号)).unwrap_or_else(|_| panic!("固定入力の画面の変換に失敗した"))
    }
}

impl UIへ描く画面 for 固定の画面 {
    type 操作 = ();
    fn uiを描く(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        egui::Area::new(egui::Id::new("固定の画面の画像の欄")).fixed_pos(egui::pos2(480.0, 360.0)).show(コンテキスト, |ui| {
            if let Some(画像) = &self.画像 {
                ui.image((画像.id(), egui::vec2(32.0, 32.0)));
            }
        });
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

fn 固定の入力(描画の通し番号: u32) -> egui::RawInput {
    let mut 入力 = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, 画面の論理寸法)),
        max_texture_side: Some(2048),
        time: Some(f64::from(描画の通し番号) / 60.0),
        predicted_dt: 1.0 / 60.0,
        focused: true,
        events: vec![egui::Event::PointerMoved(egui::pos2(500.0, 380.0))],
        ..Default::default()
    };
    入力.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(画面の倍率);
    入力
}
