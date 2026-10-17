//! 欄を描く画面の試験の準備: 長さ・名前・種類の3つの欄を egui で描き、描くたびに発した操作を確定前の欄の変更へ当て直す画面と、押す・キーの出来事の作り方。欄を持つ道具の画面と同じ流れで、確定前の欄の変更の試験が部品を操作するために使う。
#![allow(clippy::expect_used)]

use std::cell::RefCell;

use blitz_editor_core::{インスペクターの欄, 欄の値, 欄の変更, 欄の数値, 欄の見出し};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Shape, epaint::ClippedShape};
use sengen_egui::{ノード, 縦積み};

use super::確定前の欄の変更;
use crate::欄の操作;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum 試験の欄 {
    長さ,
    名前,
    種類,
}

pub(super) type 試験の操作 = 欄の操作<試験の欄>;

pub(super) fn 長さの変更(長さ: f64) -> 欄の変更<試験の欄> {
    欄の変更::new(試験の欄::長さ, 欄の値::メートル(欄の数値::new(長さ)))
}

// 長さ(1メートル)・名前(「家」)・種類(読むだけの「建物」)の3つの欄を描き、描くたびに発した操作を確定前の欄の変更へ当てる画面。
pub(super) struct 試験の画面 {
    本体: egui::Context,
    pub(super) 確定前: RefCell<確定前の欄の変更<試験の欄>>,
    pub(super) 欄の並び: Vec<インスペクターの欄<試験の欄>>,
}

impl 試験の画面 {
    pub(super) fn new() -> Self {
        let 見出し = 欄の見出し::new;
        Self {
            本体: egui::Context::default(),
            確定前: RefCell::default(),
            欄の並び: vec![
                インスペクターの欄::from書き換えられる値(見出し("長さ"), 試験の欄::長さ, 欄の値::メートル(欄の数値::new(1.0))),
                インスペクターの欄::from書き換えられる値(見出し("名前"), 試験の欄::名前, 欄の値::文字列("家".to_owned())),
                インスペクターの欄::from読むだけの値(見出し("種類"), 試験の欄::種類, 欄の値::文字列("建物".to_owned())),
            ],
        }
    }

    pub(super) fn 描く(&self, 出来事: Vec<Event>) -> (Vec<試験の操作>, Vec<ClippedShape>) {
        let mut 操作 = Vec::new();
        let 入力 = RawInput { events: 出来事, ..RawInput::default() };
        let 出力 = self.本体.run(入力, |本体| {
            egui::CentralPanel::default().show(本体, |ui| {
                let 木: ノード<試験の操作> = 縦積み(self.確定前.borrow().欄の並びの木を組む(&self.欄の並び)).into();
                操作.extend(木.描画して集める(ui));
            });
        });
        for 一つ in &操作 {
            let 当てた = self.確定前.borrow().apply操作(一つ);
            *self.確定前.borrow_mut() = 当てた;
        }
        (操作, 出力.shapes)
    }

    // 配置が落ち着くまで描いてから、文字が条件に合う部品の文字の中心の位置を返す。
    pub(super) fn 文字の位置(&self, 合うか: impl Fn(&str) -> bool) -> Pos2 {
        for _ in 0..2 {
            let _ = self.描く(Vec::new());
        }
        self.描く(Vec::new()).1.iter().find_map(|切り抜き| 文字の中心(&切り抜き.shape, &合うか)).expect("部品の文字が描かれている")
    }
}

fn 文字の中心(図形: &Shape, 合うか: &dyn Fn(&str) -> bool) -> Option<Pos2> {
    match 図形 {
        Shape::Text(文字) if 合うか(文字.galley.text()) => Some(文字.visual_bounding_rect().center()),
        Shape::Vec(中身) => 中身.iter().find_map(|図形| 文字の中心(図形, 合うか)),
        _ => None,
    }
}

pub(super) fn 押す(位置: Pos2, 押した: bool) -> Event {
    Event::PointerButton {
        pos: 位置,
        button: PointerButton::Primary,
        pressed: 押した,
        modifiers: Modifiers::NONE,
    }
}

pub(super) fn キー(キー: Key, 修飾キー: Modifiers) -> Event {
    Event::Key {
        key: キー,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: 修飾キー,
    }
}

// 位置を左クリックし、全フレームで発した操作を返す。
pub(super) fn クリックする(画面: &試験の画面, 位置: Pos2) -> Vec<試験の操作> {
    let mut 操作 = 画面.描く(vec![Event::PointerMoved(位置), 押す(位置, true)]).0;
    操作.extend(画面.描く(vec![押す(位置, false)]).0);
    操作
}
