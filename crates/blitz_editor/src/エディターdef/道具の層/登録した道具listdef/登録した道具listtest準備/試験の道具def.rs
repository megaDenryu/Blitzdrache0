//! 試験の道具: 登録した道具Listの試験が使う、届いた出来事を道具の名前を付けて書き残すだけの試験の道具(カーソルの移動では、エディターが持つ修飾キーの状態のシフトキーを読んで書き残す)と、選択・造成・建物の3つの試験の道具を登録した一覧の作り方。
//! 試験の準備のうち、出来事を受ける側の道具を作る責務を持つ。道具が借りる部品(表示・シーンビューの集まり・画面)を作るのは親のモジュールである。

use std::cell::RefCell;
use std::rc::Rc;

use blitz_chunk_editing_view::{シフトキーの状態, 建物の名乗り, 造成の名乗り, 選択の名乗り};
use blitz_editor_view::道具の名乗り;

use super::super::super::super::ファイルに揃える表示def::ファイルに揃える表示;
use super::super::super::編集の道具def::編集の道具;
use super::super::super::{道具が借りるもの, 道具の操作Result};
use super::super::登録した道具List;

/// 試験の道具が届いた出来事を書き残す先。試験の道具と試験が同じ列を読み書きするため、複製しても同じ列を指す。
#[derive(Clone, Default)]
pub(in super::super) struct 届いた出来事(Rc<RefCell<Vec<String>>>);

impl 届いた出来事 {
    pub(in super::super) fn 取り出す(&self) -> Vec<String> {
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
        self.届いた.0.borrow_mut().push(format!("{}:{出来事}", self.名乗り.識別子()));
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
        let シフトを押しているか = 借りる.シーンビュー.修飾キーの状態().シフトキーの状態() == シフトキーの状態::押している;
        self.書き残す(if シフトを押しているか { "移動(シフト)" } else { "移動" });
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

// 選択・造成・建物の名乗りの3つの試験の道具を、この順に登録した一覧。押し下げを受けるのは造成と建物の道具である。
pub(in super::super) fn 三つの道具の一覧() -> (登録した道具List, 届いた出来事) {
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
