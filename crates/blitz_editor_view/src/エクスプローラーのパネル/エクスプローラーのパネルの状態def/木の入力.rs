//! 木の行を最後に押したときだけ、シーンや構造の Delete・F2 より先にキーを受け取る。

use super::super::行を運ぶ部品::行の運搬;
use super::{エクスプローラーのパネルの変更, エクスプローラーのパネルの状態, エクスプローラーの表示};
use crate::エクスプローラーから運ばれるプレハブ;
use egui::{Context, Key, Modifiers, PointerButton};

#[derive(Debug, Clone, Default)]
pub(super) struct 木の入力 {
    pub(super) キーを受けるか: bool,
    pub(super) 取り消したか: bool,
    直前に名前を押したか: bool,
    続きのクリックか: bool,
    ダブルクリックか: bool,
    操作できるか: bool,
    pub(super) 作った行まで: bool,
    pub(super) スクロールの番号: u64,
    pub(super) 運搬: 行の運搬,
    pub(super) プレハブを運んでいるか: bool,
}

impl エクスプローラーのパネルの状態 {
    pub(crate) fn 木の入力を受ける(&mut self, 画面: &Context, 見えるか: bool, 操作できるか: bool, ほかで入力中か: bool) {
        let (押下, 放した, ダブル) = 画面.input(|入力| (入力.pointer.any_pressed(), 入力.pointer.any_released(), 入力.pointer.button_double_clicked(PointerButton::Primary)));
        self.入力.操作できるか = 操作できるか;
        if !見えるか || !操作できるか || !matches!(self.表示, エクスプローラーの表示::木を出している) {
            self.入力 = 木の入力::default();
            self.作業 = None;
            return;
        }
        self.入力.作った行まで = std::mem::take(&mut self.作った行に合わせるか);
        if self.入力.作った行まで {
            self.入力.スクロールの番号 = 画面.cumulative_frame_nr();
            画面.request_repaint();
        }
        if self.作業.is_none()
            && !egui::Popup::is_any_open(画面)
            && let Some(中身) = &self.中身
        {
            self.入力.運搬.入力を受ける(画面, 中身);
        } else {
            self.入力.運搬 = 行の運搬::default();
        }
        self.入力.プレハブを運んでいるか = egui::DragAndDrop::has_payload_of_type::<エクスプローラーから運ばれるプレハブ>(画面);
        if 押下 {
            self.入力.キーを受けるか = false;
        }
        if 放した {
            self.入力.続きのクリックか = std::mem::take(&mut self.入力.直前に名前を押したか);
            self.入力.ダブルクリックか = ダブル;
        }
        // 押して放した両方が一描画に届くと、欄の側では既に Escape を放している。
        self.入力.取り消したか = 画面.input(|入力| 入力.key_pressed(Key::Escape));
        if matches!(self.作業, Some(super::行の作業::消すか確かめる(_))) {
            if self.入力.取り消したか {
                self.作業 = None;
            }
            画面.input_mut(|入力| {
                入力.consume_key(Modifiers::NONE, Key::Delete);
                入力.consume_key(Modifiers::NONE, Key::F2);
            });
            return;
        }
        if ほかで入力中か || egui::Popup::is_any_open(画面) {
            return;
        }
        if !self.入力.キーを受けるか || self.作業.is_some() {
            return;
        }
        let キー = 画面.input_mut(|入力| [Key::F2, Key::Delete, Key::Enter].into_iter().find(|キー| 入力.consume_key(Modifiers::NONE, *キー)));
        let Some(表記) = self.選んでいる表記.clone() else { return };
        let 変更 = match キー {
            Some(Key::F2) => エクスプローラーのパネルの変更::名前を変え始めた(表記),
            Some(Key::Delete) => エクスプローラーのパネルの変更::消すか確かめる(表記),
            Some(Key::Enter) => エクスプローラーのパネルの変更::開くを押した(表記),
            _ => return,
        };
        self.入力.直前に名前を押したか = false;
        self.apply変更(変更);
    }

    pub(super) fn 名前を押した(&mut self, 表記: String) {
        let 同じ名前をもう一度 = self.入力.操作できるか && self.入力.続きのクリックか && self.選んでいる表記.as_ref() == Some(&表記);
        self.入力.続きのクリックか = false;
        self.入力.キーを受けるか = true;
        if 同じ名前をもう一度 {
            if self.入力.ダブルクリックか {
                self.ファイルを開く(&表記);
            } else {
                self.apply変更(エクスプローラーのパネルの変更::名前を変え始めた(表記));
            }
        } else {
            self.入力.直前に名前を押したか = true;
            self.行を選ぶ(表記);
        }
    }
}
