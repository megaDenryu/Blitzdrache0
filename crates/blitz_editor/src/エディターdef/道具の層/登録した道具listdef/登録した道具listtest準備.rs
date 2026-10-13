//! 登録した道具Listの試験の準備: 届いた出来事を書き残すだけの試験の道具(カーソルの移動では、エディターが持つ修飾キーの状態のシフトキーを読んで書き残す)と、道具が借りる部品(何も映していない表示・ファイルを開いておらずシーンビューを1枚も開いていないシーンビューの集まり・試験の道具の名乗りで起動した画面)と、選択・造成・建物の3つの試験の道具を登録した一覧の作り方。
#![allow(clippy::unwrap_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use blitz_chunk_editing_view::{シフトキーの状態, チャンク編集のパネル, 建物の名乗り, 造成の名乗り, 選択の名乗り};
use blitz_editor_view::{エディターのパネルの並べ方, エディターの画面, 道具の名乗り, 道具の名乗りList};

use super::super::super::ファイルに揃える表示def::ファイルに揃える表示;
use super::super::編集の道具def::編集の道具;
use super::super::{道具が借りるもの, 道具の操作Result};
use super::登録した道具List;
use crate::シーンビューdef::{シーンビューの見え方, 表示倍率};
use crate::シーンビューの集まりdef::シーンビューの集まり;

/// 試験の道具が届いた出来事を書き残す先。試験の道具と試験が同じ列を読み書きするため、複製しても同じ列を指す。
#[derive(Clone, Default)]
pub(super) struct 届いた出来事(Rc<RefCell<Vec<String>>>);

impl 届いた出来事 {
    fn 書き残す(&self, 行: String) {
        self.0.borrow_mut().push(行);
    }

    pub(super) fn 取り出す(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.borrow_mut())
    }
}

// 届いた出来事を、道具の名前を付けて書き残すだけの試験の道具。押し下げを受けるかは作るときに決める。
struct 試験の道具 {
    名乗り: 道具の名乗り,
    押し下げを受けるか: bool,
    届いた: 届いた出来事,
}

impl 試験の道具 {
    fn 書き残す(&self, 出来事: &str) {
        self.届いた.書き残す(format!("{}:{出来事}", self.名乗り.識別子()));
    }
}

impl 編集の道具 for 試験の道具 {
    fn 名乗り(&self) -> 道具の名乗り {
        self.名乗り
    }
    fn on左ボタンの押し下げ(&mut self, _借りる: &mut 道具が借りるもの<'_>) -> Option<道具の操作Result> {
        self.書き残す("押し下げ");
        self.押し下げを受けるか.then_some(道具の操作Result::絵が変わる)
    }
    fn onカーソルの移動(&mut self, 借りる: &mut 道具が借りるもの<'_>) -> 道具の操作Result {
        match 借りる.シーンビュー.修飾キーの状態().シフトキーの状態() {
            シフトキーの状態::押している => self.書き残す("移動(シフト)"),
            シフトキーの状態::押していない => self.書き残す("移動"),
        }
        道具の操作Result::絵は変わらない
    }
    fn on左ボタンを放した(&mut self, _借りる: &mut 道具が借りるもの<'_>) -> 道具の操作Result {
        self.書き残す("放した");
        道具の操作Result::絵は変わらない
    }
    fn ドラッグの途中か(&self, _表示: &ファイルに揃える表示) -> bool {
        true
    }
    fn ドラッグを取りやめる(&mut self, _借りる: &mut 道具が借りるもの<'_>) -> bool {
        self.書き残す("取りやめ");
        true
    }
    fn 選んでいるものを消す(&mut self, _借りる: &mut 道具が借りるもの<'_>) -> 道具の操作Result {
        self.書き残す("消す");
        道具の操作Result::絵が変わる
    }
    fn 選んでいるものを複製する(&mut self, _借りる: &mut 道具が借りるもの<'_>) -> 道具の操作Result {
        self.書き残す("複製");
        道具の操作Result::絵は変わらない
    }
}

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

// 選択・造成・建物の名乗りの3つの試験の道具を、この順に登録した一覧。押し下げを受けるのは造成と建物の道具である。
pub(super) fn 三つの道具の一覧() -> (登録した道具List, 届いた出来事) {
    let 届いた = 届いた出来事::default();
    let 道具 = |名乗り, 押し下げを受けるか| -> Box<dyn 編集の道具> {
        Box::new(試験の道具 {
            名乗り,
            押し下げを受けるか,
            届いた: 届いた.clone(),
        })
    };
    let 一覧 = 登録した道具List::new(vec![道具(選択の名乗り, false), 道具(造成の名乗り, true), 道具(建物の名乗り, true)]);
    (一覧, 届いた)
}
