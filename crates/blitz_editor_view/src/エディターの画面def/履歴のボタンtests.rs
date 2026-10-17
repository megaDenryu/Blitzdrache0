//! エディターの画面の履歴のボタンとキーの試験。取り消しとやり直しのボタンが発した履歴の操作が、キーで求めた操作と同じ1本の画面から求めた操作の列へ、その描画のキーの後ろに積まれることと、ファイルを開いていない画面が数字キーで道具へ渡す操作を求めないことを、egui の入力を渡して画面を実行する形で確かめる。
#![allow(clippy::unwrap_used)]

use egui::{Event, Key, Modifiers, RawInput};
use sengen_egui::{ノード, 修飾キー};

use super::{エディターの画面, 画面の操作};
use crate::{エディターのパネルの並べ方, ファイルの操作, 履歴の操作, 画面から求めた操作, 編集対象の見出し, 道具のパネル, 道具のパネルの新しい値と求める操作, 道具へ渡す操作};
use blitz_display::アプリのウインドウdef::UIへ描く画面;

// 区画に何も置かない試験の道具。
#[derive(Debug, Clone, Copy)]
pub(super) struct 何も置かない道具;

impl crate::道具の操作の表示 for 何も置かない道具 {
    fn 編集モードの名前(&self, 番号: crate::編集モードの番号) -> String {
        format!("試験のモード{}", 番号.並びの位置() + 1)
    }
    fn 番号の道具があるか(&self, _番号: crate::編集モードの番号) -> bool {
        true
    }
    fn 操作をチェック済みとして出すか(&self, _操作: 道具へ渡す操作) -> bool {
        false
    }
    fn 操作を受け付けるか(&self, _操作: 道具へ渡す操作) -> bool {
        true
    }
}

impl 道具のパネル for 何も置かない道具 {
    type 変更 = ();
    type ファイル = ();
    type 求める操作 = ();
    type 描くときに借りる資源 = ();

    fn 編集対象の見出し(&self) -> Option<編集対象の見出し> {
        None
    }

    fn 操作の案内文(&self) -> String {
        String::new()
    }

    fn 棚のカードを並べる(&self) -> Vec<ノード<()>> {
        Vec::new()
    }

    fn インスペクターの項目を並べる(&self) -> Vec<ノード<()>> {
        Vec::new()
    }

    fn 見下ろし図の木を組む(&self, _借りた資源: &(), _押している修飾キー: 修飾キー) -> ノード<()> {
        ノード::無し
    }

    fn apply変更(&self, _変更: ()) -> 道具のパネルの新しい値と求める操作<Self, ()> {
        道具のパネルの新しい値と求める操作::操作を求めない(*self)
    }

    fn apply操作(&self, _操作: 道具へ渡す操作) -> 道具のパネルの新しい値と求める操作<Self, ()> {
        道具のパネルの新しい値と求める操作::操作を求めない(*self)
    }

    fn ファイルを開いた後の値(&self, _ファイル: &()) -> Self {
        *self
    }
}

// 試験の画面。パネルの並べ方は、1280×720論理画素の領域で初めて起動したときの並べ方である。
pub(super) fn 試験の画面() -> エディターの画面<何も置かない道具> {
    エディターの画面::new(何も置かない道具, エディターのパネルの並べ方::from初めの並べ方(sengen_egui::画素の組(1280.0, 720.0)))
}

#[test]
fn 押した履歴のボタンはその描画のキーの後ろへ同じ列に積まれる() {
    let mut 画面 = 試験の画面();
    let eguiの本体 = egui::Context::default();
    let 保存のキー = Event::Key {
        key: Key::S,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    let _ = eguiの本体.run(
        RawInput {
            events: vec![保存のキー],
            ..RawInput::default()
        },
        |本体| drop(画面.to借りた資源で描く画面(&()).uiを描く(本体)),
    );

    let 渡した列 = 画面.apply操作の列(vec![画面の操作::履歴のボタンを押した(履歴の操作::取り消す), 画面の操作::履歴のボタンを押した(履歴の操作::やり直す)]);

    assert_eq!(
        渡した列,
        vec![画面から求めた操作::ファイル(ファイルの操作::保存する), 画面から求めた操作::履歴(履歴の操作::取り消す), 画面から求めた操作::履歴(履歴の操作::やり直す)]
    );
    assert_eq!(画面.apply操作の列(Vec::new()), Vec::new(), "渡した操作は列に残さない");
}

#[test]
fn ファイルを開いていない画面は数字キーを押しても道具へ渡す操作を求めない() {
    let mut 画面 = 試験の画面();
    let eguiの本体 = egui::Context::default();
    let 数字の1 = Event::Key {
        key: Key::Num1,
        physical_key: Some(Key::Num1),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let _ = eguiの本体.run(
        RawInput {
            events: vec![数字の1], ..RawInput::default()
        },
        |本体| drop(画面.to借りた資源で描く画面(&()).uiを描く(本体)),
    );
    assert_eq!(画面.apply操作の列(Vec::new()), Vec::new(), "ファイルを開いていないのに道具へ渡す操作を求めた(画面の構成の契約1)");
}
