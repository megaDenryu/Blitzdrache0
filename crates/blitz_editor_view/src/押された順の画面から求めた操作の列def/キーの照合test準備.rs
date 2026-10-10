//! キーの照合の試験の段取り: キーの照合の試験が使う、キーを押した出来事の作り方と、文字の入力の状態とファイルの有無を指定して1回の描画の出来事の列を照合する手順。照合の試験と、文字の入力とファイルの有無による照合の試験の2つが共有する。

use egui::{Event, Key, Modifiers, RawInput};

use super::押された順の画面から求めた操作の列;
use crate::{文字の入力の状態, 画面から求めた操作};

// 修飾キーを押しながら、文字と位置が同じキーを1回押した出来事。
pub(super) fn 押した(修飾キー: Modifiers, キー: Key) -> Event {
    Event::Key {
        key: キー,
        physical_key: Some(キー),
        pressed: true,
        repeat: false,
        modifiers: 修飾キー,
    }
}

// 文字の入力の状態とファイルを開いているかを指定して1回の描画の出来事の列を照合し、取り出した操作と、入力へ残ったキーの押し下げの数を返す。
pub(super) fn 照合する(出来事の列: Vec<Event>, 文字の入力: 文字の入力の状態, ファイルを開いているか: bool) -> (Vec<画面から求めた操作>, usize) {
    let eguiの本体 = egui::Context::default();
    let mut 列 = 押された順の画面から求めた操作の列::empty();
    列.直前の描画の文字の入力 = 文字の入力;
    let mut 残ったキーの数 = 0;
    let _ = eguiの本体.run(
        RawInput {
            events: 出来事の列, ..RawInput::default()
        },
        |本体| {
            列.この描画のキーを積む(本体, ファイルを開いているか);
            残ったキーの数 += 本体.input(|入力| 入力.events.iter().filter(|出来事| matches!(出来事, Event::Key { pressed: true, .. })).count());
        },
    );
    (列.渡す(), 残ったキーの数)
}

// ファイルを開いていて文字を打っていない描画として照合する。
pub(super) fn 開いていて打っていない(出来事の列: Vec<Event>) -> (Vec<画面から求めた操作>, usize) {
    照合する(出来事の列, 文字の入力の状態::打っていない, true)
}
