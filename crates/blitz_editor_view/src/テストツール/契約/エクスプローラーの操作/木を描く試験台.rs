//! 実際に描かれた名前の座標へマウスを送り、通常の入力欄・選択ボタン・ドラッグの組み合わせを通す。

use crate::{エクスプローラーのパネルの状態, エクスプローラーの中身, 文字の入力の状態};
use blitz_editor_core::プロジェクトフォルダーの中のフォルダーの位置;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

#[derive(Default)]
pub(super) struct 試験台 {
    pub(super) 木: エクスプローラーのパネルの状態,
    pub(super) 本体: egui::Context,
    時刻: f64,
    文字の入力中か: bool,
    表示: Vec<(String, Pos2)>,
}

pub(super) fn 中身(名前の列: &[&str]) -> Result<エクスプローラーの中身, Box<dyn std::error::Error>> {
    let 列 = 名前の列.iter().map(|名前| プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(None, 名前)).collect::<Result<_, _>>()?;
    Ok(エクスプローラーの中身::new(列, vec![], 0))
}

impl 試験台 {
    pub(super) fn 新規() -> Result<Self, Box<dyn std::error::Error>> {
        let mut 台 = Self::default();
        台.木.中身を受ける(中身(&["青", "赤"])?);
        台.描く(vec![]);
        台.描く(vec![]);
        Ok(台)
    }

    pub(super) fn 描く(&mut self, 出来事: Vec<Event>) {
        self.時刻 += 0.02;
        let 入力 = RawInput {
            time: Some(self.時刻),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(360.0, 220.0))),
            events: 出来事,
            ..RawInput::default()
        };
        let mut 変更 = Vec::new();
        let 出力 = self.本体.run(入力, |本体| {
            self.木.木の入力を受ける(本体, true, true, self.文字の入力中か);
            変更 = egui::CentralPanel::default().show(本体, |領域| self.木.木を組む(true).描画して集める(領域)).inner;
            self.文字の入力中か = 文字の入力の状態::from描いた後の出力(本体).打っている最中か();
        });
        self.表示.clear();
        for 部品 in 出力.shapes {
            self.文字の位置を拾う(&部品.shape, 部品.clip_rect);
        }
        for 操作 in 変更 {
            self.木.apply変更(操作);
        }
    }

    fn 文字の位置を拾う(&mut self, 部品: &Shape, 枠: Rect) {
        match 部品 {
            Shape::Text(文字) if 枠.contains(文字.visual_bounding_rect().center()) => self.表示.push((文字.galley.text().to_owned(), 文字.visual_bounding_rect().center())),
            Shape::Vec(集まり) => 集まり.iter().for_each(|部品| self.文字の位置を拾う(部品, 枠)),
            _ => {}
        }
    }

    pub(super) fn 位置(&self, 名前: &str) -> Result<Pos2, String> {
        self.表示.iter().find(|(文, _)| 文 == 名前).map(|(_, 位置)| *位置).ok_or_else(|| format!("「{名前}」がありません。表示: {:?}", self.表示))
    }

    pub(super) fn 押す(&mut self, 名前: &str) -> Result<(), String> {
        let 位置 = self.位置(名前)?;
        self.描く(vec![Event::PointerMoved(位置), 左ボタン(位置, true)]);
        self.描く(vec![左ボタン(位置, false)]);
        self.描く(vec![]);
        Ok(())
    }

    pub(super) fn 間を置く(&mut self) {
        self.時刻 += 0.6;
    }

    pub(super) fn キーを押す(&mut self, キー: Key) {
        let 入力 = |押した| Event::Key {
            key: キー,
            physical_key: None,
            pressed: 押した,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.描く(vec![入力(true), 入力(false)]);
        self.描く(vec![]);
    }
}

pub(super) fn 左ボタン(位置: Pos2, 押した: bool) -> Event {
    Event::PointerButton {
        pos: 位置,
        button: PointerButton::Primary,
        pressed: 押した,
        modifiers: Modifiers::NONE,
    }
}
