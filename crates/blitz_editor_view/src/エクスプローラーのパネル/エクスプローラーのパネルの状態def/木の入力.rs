//! @explain @contract 木の行を最後に押したときだけ、シーンや構造の Delete・F2 より先にキーを受け取る。

use super::super::行を運ぶ部品::行の運搬;
use super::{エクスプローラーのパネルの変更, エクスプローラーのパネルの状態, エクスプローラーの表示};
use crate::エクスプローラーから運ばれるプレハブ;
use egui::{Context, Key, Modifiers};

/// @proof 木の入力の受け付けとは、この描画でエクスプローラーの木が利用者の入力をどこまで受けるかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 木の入力の受け付け {
    /// @contract パネルが見えないか、再生中で編集できない。木での作業もやめる。
    受けない,
    /// @contract 文字の入力やほかの画面が開いている。行を押すことだけを受け、キーとドラッグは受けない。
    押すだけ受ける,
    全部受ける,
}

#[derive(Debug, Clone, Default)]
pub(super) struct 木の入力 {
    pub(super) キーを受けるか: bool,
    pub(super) 取り消したか: bool,
    直前に名前を押したか: bool,
    続きのクリックか: bool,
    ダブルクリックか: bool,
    最後に放した時刻: Option<f64>,
    操作できるか: bool,
    pub(super) 作った行まで: bool,
    pub(super) スクロールの番号: u64,
    pub(super) 運搬: 行の運搬,
    pub(super) プレハブを運んでいるか: bool,
}

impl エクスプローラーのパネルの状態 {
    pub(crate) fn 木の入力を受ける(&mut self, 画面: &Context, 受け付け: 木の入力の受け付け) {
        let (押下, 放した, 時刻) = 画面.input(|入力| (入力.pointer.any_pressed(), 入力.pointer.any_released(), 入力.time));
        if 受け付け == 木の入力の受け付け::受けない || !matches!(self.表示, エクスプローラーの表示::木を出している) {
            self.入力 = 木の入力::default();
            self.作業 = None;
            return;
        }
        self.入力.操作できるか = true;
        let ほかで入力中か = 受け付け == 木の入力の受け付け::押すだけ受ける;
        self.入力.作った行まで = std::mem::take(&mut self.作った行に合わせるか);
        if self.入力.作った行まで {
            self.入力.スクロールの番号 = 画面.cumulative_frame_nr();
            画面.request_repaint();
        }
        if !ほかで入力中か
            && self.作業.is_none()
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
            // @external @purpose ほかの行を押してからすぐ二度押すと、画面全体では三度押しになる。名前どうしの間隔で決める。
            let 間隔 = 画面.options(|設定| 設定.input_options.max_double_click_delay);
            self.入力.ダブルクリックか = self.入力.最後に放した時刻.replace(時刻).is_some_and(|前| 時刻 - 前 < 間隔);
        }
        // @external 押して放した両方が一描画に届くと、欄の側では既に Escape を放している。
        self.入力.取り消したか = 画面.input(|入力| 入力.key_pressed(Key::Escape));
        if !ほかで入力中か && !egui::Popup::is_any_open(画面) {
            self.木のキーを受ける(画面);
        }
    }

    fn 木のキーを受ける(&mut self, 画面: &Context) {
        if matches!(self.作業, Some(super::行の作業::消すか確かめる(_))) {
            // @contract @explain 確かめているあいだのキーは、シーンや構造の近道キーへ通さずに捨てる。
            let [やめる, ..] = 画面.input_mut(|入力| [Key::Escape, Key::F2, Key::Delete, Key::Enter].map(|キー| 入力.consume_key(Modifiers::NONE, キー)));
            if やめる {
                self.作業 = None;
            }
            return;
        }
        if !self.入力.キーを受けるか || self.作業.is_some() {
            return;
        }
        // @purpose @contract 同時に押したキーの残りが、シーンで選んでいる物にまで効かないようにする。
        let [改名, 削除, 開く] = 画面.input_mut(|入力| [Key::F2, Key::Delete, Key::Enter].map(|キー| 入力.consume_key(Modifiers::NONE, キー)));
        if self.入力.取り消したか {
            return;
        }
        let Some(表記) = self.選んでいる表記.clone() else { return };
        let 変更 = match (改名, 削除, 開く) {
            (true, _, _) => エクスプローラーのパネルの変更::名前を変え始めた(表記),
            (_, true, _) => エクスプローラーのパネルの変更::消すか確かめる(表記),
            (_, _, true) => エクスプローラーのパネルの変更::開くを押した(表記),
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
