//! 押したキーと修飾キーから、取り消しかやり直しのキーとほかのキーの入力を正しく分けることを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。

use super::受けたキーの種類;
use egui::Modifiers;
use winit::keyboard::{Key, NamedKey};

fn 文字(文字: &str) -> Key {
    Key::Character(文字.into())
}

#[test]
fn ctrlを伴うzとyは大文字でも小文字でも取り消しかやり直しのキーである() {
    for 押したキー in [文字("z"), 文字("Z"), 文字("y"), 文字("Y")] {
        assert_eq!(受けたキーの種類::from押したキー(&押したキー, Modifiers::COMMAND), 受けたキーの種類::取り消しかやり直しのキー);
    }
    assert_eq!(受けたキーの種類::from押したキー(&文字("Z"), Modifiers::COMMAND.plus(Modifiers::SHIFT)), 受けたキーの種類::取り消しかやり直しのキー);
}

#[test]
fn ctrlを伴わないかaltを伴うzとほかの文字はほかのキーの入力である() {
    assert_eq!(受けたキーの種類::from押したキー(&文字("z"), Modifiers::NONE), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&文字("z"), Modifiers::COMMAND.plus(Modifiers::ALT)), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&文字("s"), Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&Key::Named(NamedKey::Delete), Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
}

#[test]
fn 文字の変換の出来事はほかのキーの入力でありウインドウの出来事はキーでない() {
    let 変換 = winit::event::WindowEvent::Ime(winit::event::Ime::Commit("あ".into()));
    assert_eq!(受けたキーの種類::from出来事(&変換, Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from出来事(&winit::event::WindowEvent::Focused(true), Modifiers::NONE), 受けたキーの種類::キーでない);
}
