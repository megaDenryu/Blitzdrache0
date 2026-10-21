//! テクスチャの更新のテストが共有する画面と固定の入力。固定の画像を1枚描く画面と、登録した画像へ差分を1回ずつ出す画面を持ち、その画面を変換器へ通す固定の入力を作る。
//! 入力は画面の矩形・倍率・時刻・予測した1描画の秒数・イベント列をすべて固定し、実時計もOSのフォント探索も使わない。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「5. ウインドウなしで画面を変換する」

use crate::アプリのウインドウdef::{UIへ描く画面, UI描画の変換の成果, UI描画の変換器, 再描画の要求, 画面の応答};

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
    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        egui::Area::new(egui::Id::new("固定の画面の画像の欄")).fixed_pos(egui::pos2(480.0, 360.0)).show(コンテキスト, |ui| {
            if let Some(画像) = &self.画像 {
                ui.image((画像.id(), egui::vec2(32.0, 32.0)));
            }
        });
        画面の応答::new(Vec::new(), 再描画の要求::要求なし)
    }
}

/// 登録した画像へ、次の描画で差分を1回だけ出す画面。差分の位置が無ければ全体の差分になり、画像をまだ持たなければ登録になる。
pub(super) struct 差分を出す画面 {
    画像: Option<egui::TextureHandle>,
    次の差分: Option<(Option<[usize; 2]>, egui::ColorImage)>,
}

impl 差分を出す画面 {
    /// 画像をまだ持たない画面を作る。
    pub(super) fn new() -> Self {
        Self { 画像: None, 次の差分: None }
    }

    /// 次の描画で出す差分を決める。位置が `Some` なら部分の差分、`None` なら全体の差分になる。
    pub(super) fn 次の差分を決める(&mut self, 位置: Option<[usize; 2]>, 画像: egui::ColorImage) {
        self.次の差分 = Some((位置, 画像));
    }
}

impl UIへ描く画面 for 差分を出す画面 {
    type 操作 = ();
    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        if let Some((位置, 画像)) = self.次の差分.take() {
            match (&mut self.画像, 位置) {
                (Some(ハンドル), Some(位置)) => ハンドル.set_partial(位置, 画像, egui::TextureOptions::NEAREST),
                (Some(ハンドル), None) => ハンドル.set(画像, egui::TextureOptions::NEAREST),
                (保持, _) => *保持 = Some(コンテキスト.load_texture("差分の画像", 画像, egui::TextureOptions::NEAREST)),
            }
        }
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
