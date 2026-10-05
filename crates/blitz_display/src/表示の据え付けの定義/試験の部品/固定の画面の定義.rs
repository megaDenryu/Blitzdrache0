//! 試験が渡す画面に、画像・利用者の番号で指す画像・スクロールで切り取る欄を足す固定の画面と入力。
//! 入力は画面の矩形・倍率・時刻・予測した1描画の秒数・イベント列をすべて固定し、実時計もOSのフォント探索も使わない。

use super::super::{UIへ描く画面, UI描画の変換の成果, UI描画の変換器, 画面の応答};

const 画面の論理寸法: egui::Vec2 = egui::vec2(800.0, 600.0);
const 画面の倍率: f32 = 1.25; // 物理画素への丸めを通すため、整数でない倍率にする
const 画像の一辺: usize = 4;

/// 固定入力と固定画像で呼び出し側の画面を観測する試験用の画面。
pub struct 固定の画面<画面> {
    画面: 画面,
    画像: Option<egui::TextureHandle>,
}

impl<画面: UIへ描く画面> 固定の画面<画面> {
    /// 固定画像を登録して、観測する画面を保持する。
    pub fn 生成する(コンテキスト: &egui::Context, 画面: 画面) -> Self {
        let 画素: Vec<u8> = (0..画像の一辺 * 画像の一辺 * 4).map(|添字| u8::try_from(添字 * 7 % 256).unwrap_or_else(|_| panic!("固定画像の画素がu8を超えた"))).collect();
        let 画像 = egui::ColorImage::from_rgba_unmultiplied([画像の一辺, 画像の一辺], &画素);
        Self {
            画面,
            画像: Some(コンテキスト.load_texture("固定の画像", 画像, egui::TextureOptions::NEAREST)),
        }
    }

    /// 固定画像のeguiの識別子を返す。
    pub fn 画像のeguiの識別子(&self) -> egui::TextureId {
        self.画像.as_ref().map(egui::TextureHandle::id).unwrap_or_else(|| panic!("固定画像を手放した後に識別子を求めた"))
    }

    /// 固定画像の同じ位置へ同じ画素を書き込む。
    pub fn 画像の一部を書き換える(&mut self) {
        let 書き換える画像 = egui::ColorImage::from_rgba_unmultiplied([2, 2], &[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128]);
        self.画像
            .as_mut()
            .unwrap_or_else(|| panic!("固定画像を手放した後に部分更新を求めた"))
            .set_partial([1, 1], 書き換える画像, egui::TextureOptions::NEAREST);
    }

    // eguiは、手放した画像を次の描画の差分で削除する。
    /// 次の描画で削除を観測できるよう固定画像を手放す。
    pub fn 画像を手放す(&mut self) {
        self.画像 = None;
    }

    /// 通し番号から固定の時刻を作り、本番の変換器へ通す。
    pub fn 描いて変換する(&mut self, 変換器: &mut UI描画の変換器, 描画の通し番号: u32) -> UI描画の変換の成果<画面::操作> {
        変換器.画面を描いて変換する(self, 固定の入力(描画の通し番号)).unwrap_or_else(|_| panic!("固定入力の画面の変換に失敗した"))
    }
}

impl<画面: UIへ描く画面> UIへ描く画面 for 固定の画面<画面> {
    type 操作 = 画面::操作;
    fn uiを描く(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        let 応答 = self.画面.uiを描く(コンテキスト);
        画像の欄を描く(コンテキスト, self.画像.as_ref());
        応答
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
