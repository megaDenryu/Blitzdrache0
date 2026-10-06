//! キーで求められた操作の試験。文書の操作と履歴の操作のキーが混ざって1回の描画に届いたとき、種類で並べ替えずに押された順に取り出すことと、Ctrl+Shift+Z を取り消しでなくやり直しとして取り出すことと、取り出したキーをほかの部品へ残さないことを確かめる。

use egui::{Event, Key, Modifiers, RawInput};

use super::キーで求められた操作;
use crate::{履歴の操作, 文書の操作};

// 修飾キーを押しながらキーを1回押した出来事。
fn キーを押した出来事(修飾キー: Modifiers, キー: Key) -> Event {
    Event::Key {
        key: キー,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: 修飾キー,
    }
}

// 出来事の列を1回の描画の入力として egui へ渡し、取り出した操作と、取り出した後に入力へ残ったキーの押し下げの数を返す。
fn 出来事の列から取り出す(出来事の列: Vec<Event>) -> (Vec<キーで求められた操作>, usize) {
    let eguiの本体 = egui::Context::default();
    let mut 取り出した操作 = Vec::new();
    let mut 残ったキーの数 = 0;
    let _ = eguiの本体.run(
        RawInput {
            events: 出来事の列, ..RawInput::default()
        },
        |本体| {
            取り出した操作.extend(キーで求められた操作::押されたキーから押された順に取り出す(本体));
            残ったキーの数 += 本体.input(|入力| 入力.events.iter().filter(|出来事| matches!(出来事, Event::Key { pressed: true, .. })).count());
        },
    );
    (取り出した操作, 残ったキーの数)
}

#[test]
fn 取り消してから保存したキーは取り消しを保存より先に取り出す() {
    let (取り出した操作, 残ったキーの数) = 出来事の列から取り出す(vec![キーを押した出来事(Modifiers::COMMAND, Key::Z), キーを押した出来事(Modifiers::COMMAND, Key::S)]);
    assert_eq!(取り出した操作, vec![キーで求められた操作::履歴(履歴の操作::取り消す), キーで求められた操作::文書(文書の操作::保存する)]);
    assert_eq!(残ったキーの数, 0);
}

#[test]
fn 保存してから取り消したキーは保存を取り消しより先に取り出す() {
    let (取り出した操作, _) = 出来事の列から取り出す(vec![キーを押した出来事(Modifiers::COMMAND, Key::S), キーを押した出来事(Modifiers::COMMAND, Key::Z)]);
    assert_eq!(取り出した操作, vec![キーで求められた操作::文書(文書の操作::保存する), キーで求められた操作::履歴(履歴の操作::取り消す)]);
}

#[test]
fn シフトを足した取り消しのキーはやり直しとして取り出し組み合わせに当たらないキーは入力へ残す() {
    let (取り出した操作, 残ったキーの数) = 出来事の列から取り出す(vec![
        キーを押した出来事(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z),
        キーを押した出来事(Modifiers::NONE, Key::Z),
        キーを押した出来事(Modifiers::COMMAND, Key::Y),
    ]);
    assert_eq!(取り出した操作, vec![キーで求められた操作::履歴(履歴の操作::やり直す), キーで求められた操作::履歴(履歴の操作::やり直す)]);
    assert_eq!(残ったキーの数, 1, "修飾キーの無い Z は文字の入力として欄へ届ける");
}
