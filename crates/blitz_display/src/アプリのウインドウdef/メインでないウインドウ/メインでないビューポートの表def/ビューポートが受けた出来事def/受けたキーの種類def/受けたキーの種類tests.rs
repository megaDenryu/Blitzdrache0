//! 押したキーと修飾キーから、取り消しかやり直しのキーとほかのキーの入力を、メインのウインドウの egui_winit と同じ規則(出す文字が egui の知るキーなら文字、知らなければ位置)で分けることを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。

use super::受けたキーの種類;
use egui::Modifiers;
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

fn 文字(文字: &str) -> Key {
    Key::Character(文字.into())
}

fn 位置(キー: KeyCode) -> PhysicalKey {
    PhysicalKey::Code(キー)
}

#[test]
fn ctrlを伴うzとyは大文字でも小文字でも取り消しかやり直しのキーである() {
    for (押したキー, キーの位置) in [(文字("z"), KeyCode::KeyZ), (文字("Z"), KeyCode::KeyZ), (文字("y"), KeyCode::KeyY), (文字("Y"), KeyCode::KeyY)] {
        assert_eq!(受けたキーの種類::from押したキー(&押したキー, &位置(キーの位置), Modifiers::COMMAND), 受けたキーの種類::取り消しかやり直しのキー);
    }
    assert_eq!(
        受けたキーの種類::from押したキー(&文字("Z"), &位置(KeyCode::KeyZ), Modifiers::COMMAND.plus(Modifiers::SHIFT)),
        受けたキーの種類::取り消しかやり直しのキー
    );
}

#[test]
fn ctrlを伴わないかaltを伴うzとほかの文字はほかのキーの入力である() {
    assert_eq!(受けたキーの種類::from押したキー(&文字("z"), &位置(KeyCode::KeyZ), Modifiers::NONE), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&文字("z"), &位置(KeyCode::KeyZ), Modifiers::COMMAND.plus(Modifiers::ALT)), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&文字("s"), &位置(KeyCode::KeyS), Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&Key::Named(NamedKey::Delete), &位置(KeyCode::Delete), Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
}

#[test]
fn 出す文字がeguiの知らないキーならキーボードの上の位置で読む() {
    assert_eq!(受けたキーの種類::from押したキー(&Key::Named(NamedKey::Process), &位置(KeyCode::KeyZ), Modifiers::COMMAND), 受けたキーの種類::取り消しかやり直しのキー);
    assert_eq!(受けたキーの種類::from押したキー(&文字("つ"), &位置(KeyCode::KeyZ), Modifiers::COMMAND), 受けたキーの種類::取り消しかやり直しのキー);
    assert_eq!(受けたキーの種類::from押したキー(&文字("ん"), &位置(KeyCode::KeyY), Modifiers::COMMAND), 受けたキーの種類::取り消しかやり直しのキー);
}

#[test]
fn 出す文字がeguiの知るキーなら位置でなく文字で読む() {
    assert_eq!(受けたキーの種類::from押したキー(&文字("w"), &位置(KeyCode::KeyZ), Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from押したキー(&文字("z"), &位置(KeyCode::KeyW), Modifiers::COMMAND), 受けたキーの種類::取り消しかやり直しのキー);
}

#[test]
fn 文字の変換の出来事はほかのキーの入力でありウインドウの出来事はキーでない() {
    let 変換 = winit::event::WindowEvent::Ime(winit::event::Ime::Commit("あ".into()));
    assert_eq!(受けたキーの種類::from出来事(&変換, Modifiers::COMMAND), 受けたキーの種類::ほかのキーの入力);
    assert_eq!(受けたキーの種類::from出来事(&winit::event::WindowEvent::Focused(true), Modifiers::NONE), 受けたキーの種類::キーでない);
}
