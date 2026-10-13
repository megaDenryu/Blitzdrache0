//! 登録した道具Listの試験の準備: 道具が借りる部品(何も映していない表示・ファイルを開いておらずシーンビューを1枚も開いていないシーンビューの集まり・試験の道具の名乗りで起動した画面)の作り方。届いた出来事を書き残すだけの試験の道具と、それを3つ登録した一覧は、子のモジュール `試験の道具` が持つ。
#![allow(clippy::unwrap_used)]

#[path = "登録した道具listtest準備/試験の道具def.rs"]
mod 試験の道具def;

pub(super) use 試験の道具def::{三つの道具の一覧, 届いた出来事};

use std::sync::Arc;
use std::time::Instant;

use blitz_chunk_editing_view::チャンク編集のパネル;
use blitz_editor_view::{エディターのパネルの並べ方, エディターの画面, 道具の名乗りList};

use super::super::super::ファイルに揃える表示def::ファイルに揃える表示;
use super::super::道具が借りるもの;
use crate::シーンビューdef::{シーンビューの見え方, 表示倍率};
use crate::シーンビューの集まりdef::シーンビューの集まり;

// 道具が借りる部品(何も映していない表示・ファイルを開いておらずシーンビューを1枚も開いていないシーンビューの集まり・3つの試験の道具の名乗りで起動した画面)。
pub(super) struct 借りる部品 {
    pub(super) 表示: ファイルに揃える表示,
    pub(super) シーンビュー: シーンビューの集まり,
    pub(super) 画面: エディターの画面<チャンク編集のパネル>,
}

impl 借りる部品 {
    pub(super) fn new(名乗りの並び: 道具の名乗りList) -> Self {
        Self {
            表示: ファイルに揃える表示::empty(),
            シーンビュー: シーンビューの集まり::try_new(シーンビューの見え方::try_new().unwrap(), 表示倍率::等倍()).unwrap(),
            画面: エディターの画面::new(チャンク編集のパネル::new(Arc::new(名乗りの並び)), エディターのパネルの並べ方::from初めの並べ方(sengen_egui::画素の組(1280.0, 720.0))),
        }
    }

    pub(super) fn 借りる(&mut self) -> 道具が借りるもの<'_> {
        道具が借りるもの {
            表示: &mut self.表示,
            シーンビュー: &self.シーンビュー,
            宛先: None,
            画面: &mut self.画面,
            開いた: None,
            今: Instant::now(),
        }
    }
}
