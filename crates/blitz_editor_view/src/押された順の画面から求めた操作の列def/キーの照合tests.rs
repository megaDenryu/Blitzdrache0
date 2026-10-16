//! キーの照合の試験。種類の違う操作が混ざって1回の描画に届いたとき押された順に取り出すことと、修飾キーが完全に一致したときだけ当てること(Ctrl+Shift+S は名前を付けて保存、Ctrl+Shift+N は何もしない)と、数字キーを位置で読むことと、押し続けた繰り返しで求める操作と求めない操作を分けることを確かめる。

use egui::{Event, Key, Modifiers, RawInput};

use super::{
    キーの照合test準備::{押した, 開いていて打っていない},
    押された順の画面から求めた操作の列,
};
use crate::{ファイルの操作, 履歴の操作, 画面から求めた操作, 編集モードの番号, 道具へ渡す操作, 選んでいるものの操作};

#[test]
fn 種類の違う操作は押された順に取り出しキーを入力から消す() {
    let (操作, 残り) = 開いていて打っていない(vec![
        押した(Modifiers::NONE, Key::Delete),
        押した(Modifiers::COMMAND, Key::Z),
        押した(Modifiers::COMMAND, Key::S),
        押した(Modifiers::NONE, Key::Escape),
    ]);
    let 期待 = vec![
        画面から求めた操作::選んでいるもの(選んでいるものの操作::削除する),
        画面から求めた操作::履歴(履歴の操作::取り消す),
        画面から求めた操作::ファイル(ファイルの操作::保存する),
        画面から求めた操作::選んでいるもの(選んでいるものの操作::選択を外す),
    ];
    assert_eq!(操作, 期待);
    assert_eq!(残り, 0);
}

#[test]
fn 修飾キーが完全に一致したときだけ当てる() {
    let (操作, _) = 開いていて打っていない(vec![
        押した(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S),
        押した(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z),
        押した(Modifiers::COMMAND, Key::Y),
        押した(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::N),
        押した(Modifiers::SHIFT, Key::Delete),
    ]);
    let 期待 = vec![
        画面から求めた操作::ファイル(ファイルの操作::名前を付けて保存する),
        画面から求めた操作::履歴(履歴の操作::やり直す),
        画面から求めた操作::履歴(履歴の操作::やり直す),
    ];
    assert_eq!(操作, 期待, "定義の無い組み合わせに操作を当てた");
}

#[test]
fn 数字キーは文字でなくキーボードの上の位置で読む() {
    let 記号を出した1の位置のキー = Event::Key {
        key: Key::Exclamationmark,
        physical_key: Some(Key::Num1),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let (操作, 残り) = 開いていて打っていない(vec![記号を出した1の位置のキー, 押した(Modifiers::NONE, Key::Num8)]);
    let 番号 = |数| 編集モードの番号::new(数).map(|番号| 画面から求めた操作::道具(道具へ渡す操作::編集モードを選ぶ(番号)));
    assert_eq!(操作.into_iter().map(Some).collect::<Vec<_>>(), vec![番号(1), 番号(8)]);
    assert_eq!(残り, 0);
}

#[test]
fn 押し続けた繰り返しは取り消しでは求め削除では求めない() {
    let 本体 = egui::Context::default();
    let 押下 = vec![押した(Modifiers::COMMAND, Key::Z), 押した(Modifiers::NONE, Key::Delete)];
    // egui は repeat を押下状態から計算し直すため、同じ Context に初回の押下を先に渡す。
    let _ = 本体.run(RawInput { events: 押下.clone(), ..RawInput::default() }, |_| {});
    let mut 列 = 押された順の画面から求めた操作の列::empty();
    let mut 残り = 0;
    let _ = 本体.run(RawInput { events: 押下, ..RawInput::default() }, |本体| {
        列.この描画のキーを積む(本体, true);
        残り = 本体.input(|入力| 入力.events.iter().filter(|出来事| matches!(出来事, Event::Key { pressed: true, .. })).count());
    });
    assert_eq!(列.渡す(), vec![画面から求めた操作::履歴(履歴の操作::取り消す)]);
    assert_eq!(残り, 0, "照合したキーは繰り返しでも部品へ届けない");
}
