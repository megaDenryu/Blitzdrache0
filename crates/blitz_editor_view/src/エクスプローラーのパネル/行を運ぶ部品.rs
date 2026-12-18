//! @contract @purpose プレハブは従来のままシーンや構造へも運べる。ほかの行には専用の型を使い、関係のないドラッグは受け取らない。

use crate::{エクスプローラーから運ばれるプレハブ, エクスプローラーのパネルの変更, エクスプローラーの中身};
use blitz_editor_core::プロジェクトの置き先;
use egui::{Context, DragAndDrop, Id, Rect};
use sengen_egui::{ノード, 付け足せる, 余白画素, 落とし先, 部品の矩形の記録};
use std::collections::BTreeMap;

#[derive(Clone)]
struct 運んでいる行(String);

// @rejected @explain ドラッグだけを受ける領域を選択ボタンの上に重ねるとクリックを奪ってしまう。
// 押した描画だけ名前の矩形を記録し、本当に押されたボタンがドラッグに変わったときに運び始める。
#[derive(Clone, Default)]
pub(super) struct 行の運搬 {
    pub(super) 木の範囲: 部品の矩形の記録,
    押したボタン: Option<(Id, Rect)>,
    名前の矩形: BTreeMap<String, 部品の矩形の記録>,
    候補: Option<(Id, String)>,
}

impl std::fmt::Debug for 行の運搬 {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        書き手.debug_struct("行の運搬").field("候補", &self.候補).finish_non_exhaustive()
    }
}

impl 行の運搬 {
    pub(super) fn 名前を記録する(&self, 表記: &str, 部品: ノード<エクスプローラーのパネルの変更>) -> ノード<エクスプローラーのパネルの変更> {
        match self.名前の矩形.get(表記) {
            Some(記録) => 部品.矩形を記録する(記録),
            None => 部品,
        }
    }

    pub(super) fn 入力を受ける(&mut self, 画面: &Context, 中身: &エクスプローラーの中身) {
        let (押した, 運ぶ, 放した) = 画面.input(|入力| (入力.pointer.primary_pressed(), 入力.pointer.is_decidedly_dragging(), !入力.pointer.primary_down()));
        if 押した {
            // @purpose @contract 別のパネルで押したときに、プロジェクトの全項目の記録を作らない。
            self.押したボタン = 押したボタン(画面).filter(|(_, 矩形)| self.木の範囲.矩形().is_some_and(|木| 木.eguiへ渡す値().contains(矩形.center())));
            self.候補 = None;
            if self.押したボタン.is_some() {
                let フォルダー = 中身.フォルダーlist().iter().map(|位置| 位置.to斜線で区切った表記());
                let ファイル = 中身.ファイルlist().iter().map(|項目| 項目.位置().to斜線で区切った表記());
                self.名前の矩形 = フォルダー.chain(ファイル).map(|表記| (表記, 部品の矩形の記録::default())).collect();
            }
        } else if let Some((識別子, ボタン)) = self.押したボタン.take() {
            self.候補 = std::mem::take(&mut self.名前の矩形).into_iter().find_map(|(表記, 記録)| (記録.矩形()?.eguiへ渡す値() == ボタン).then_some((識別子, 表記)));
        }
        if 運ぶ
            && let Some((識別子, 表記)) = self.候補.take()
            && !DragAndDrop::has_any_payload(画面)
        {
            if !放した {
                画面.set_dragged_id(識別子);
            }
            if let Some(プレハブ) = 中身.findファイル(&表記).and_then(|ファイル| ファイル.find運べるプレハブ()) {
                DragAndDrop::set_payload(画面, プレハブ.clone());
            } else {
                DragAndDrop::set_payload(画面, 運んでいる行(表記));
            }
        }
        if 放した {
            *self = Self::default();
        }
    }
}

// @purpose @contract 重なった別のパネルを押したときに背後の行を運ばないよう、位置だけでなく反応も見る。
fn 押したボタン(画面: &Context) -> Option<(Id, Rect)> {
    let 重なる = 画面.interaction_snapshot(|入力| 入力.contains_pointer.clone());
    重なる.into_iter().find_map(|識別子| {
        let 反応 = 画面.read_response(識別子)?;
        if !反応.sense.senses_click() || !反応.is_pointer_button_down_on() {
            return None;
        }
        let 矩形 = 反応.rect.intersect(反応.interact_rect);
        Some((識別子, 画面.layer_transform_to_global(反応.layer_id).map_or(矩形, |変換| 変換 * 矩形)))
    })
}

pub(super) fn 落とせる行(置き先: プロジェクトの置き先, 部品: ノード<エクスプローラーのパネルの変更>, プレハブを運んでいるか: bool) -> ノード<エクスプローラーのパネルの変更> {
    let 欄 = if プレハブを運んでいるか {
        落とし先(部品, move |プレハブ: エクスプローラーから運ばれるプレハブ| {
            エクスプローラーのパネルの変更::フォルダーに落とした(プレハブ.相対パス().to斜線で区切った表記(), 置き先.clone())
        })
    } else {
        落とし先(部品, move |行: 運んでいる行| エクスプローラーのパネルの変更::フォルダーに落とした(行.0, 置き先.clone()))
    };
    欄.with運ばれている間だけ枠を描く().with内余白(余白画素(0)).into()
}
