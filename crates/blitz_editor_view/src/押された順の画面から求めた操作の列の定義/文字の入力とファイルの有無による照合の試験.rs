//! 文字の入力とファイルの有無による照合の試験。文字を打っている最中は Ctrl を伴う近道だけを当ててほかのキーを入力欄へ残すことと、打っていないあいだは視点を動かすキーと数字キーを部品へ残さないことと、ファイルを開いていなければ道具の操作を当てずファイルの操作は当てることを確かめる。

use egui::{Key, Modifiers};

use super::キーの照合の試験の段取り::{押した, 照合する, 開いていて打っていない};
use crate::{ファイルの操作, 履歴の操作, 文字の入力の状態, 画面から求めた操作};

#[test]
fn 打っている最中はctrlを伴う近道だけを当てほかのキーを入力欄へ残す() {
    let 出来事の列 = vec![押した(Modifiers::NONE, Key::Delete), 押した(Modifiers::NONE, Key::Num2), 押した(Modifiers::NONE, Key::W), 押した(Modifiers::COMMAND, Key::Z)];
    let (操作, 残り) = 照合する(出来事の列, 文字の入力の状態::文字か数を打っている最中, true);
    assert_eq!(操作, vec![画面から求めた操作::履歴(履歴の操作::取り消す)]);
    assert_eq!(残り, 3, "入力欄が受けるはずのキーを取り出した");
}

#[test]
fn 打っていないあいだは視点を動かすキーと数字キーを部品へ残さない() {
    let (操作, 残り) = 開いていて打っていない(vec![押した(Modifiers::NONE, Key::W), 押した(Modifiers::SHIFT, Key::ArrowLeft), 押した(Modifiers::NONE, Key::Num9), 押した(Modifiers::NONE, Key::X)]);
    assert_eq!(操作, Vec::new());
    assert_eq!(残り, 1, "視点を動かすキーと数字キーだけを消し、ほかのキーは残す");
}

#[test]
fn ファイルを開いていなければ道具の操作を当てずファイルの操作は当てる() {
    let (操作, 残り) = 照合する(vec![押した(Modifiers::NONE, Key::Delete), 押した(Modifiers::COMMAND, Key::O)], 文字の入力の状態::打っていない, false);
    assert_eq!(操作, vec![画面から求めた操作::ファイル(ファイルの操作::開く)]);
    assert_eq!(残り, 1);
}
