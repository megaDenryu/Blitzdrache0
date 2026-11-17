//! 文字の入力中のキーの仕様は、文字か数を打っている最中の単独のキーと Ctrl を伴うショートカットの効き方を守る。

use std::sync::Arc;

use egui::{Event, Key, Modifiers};

use crate::押された順の画面から求めた操作listdef::押された順の画面から求めた操作List;
use crate::{エディターの操作の宣言List, ファイルを映すパネルの名乗りList, 再生の有無, 履歴の操作, 画面から求めた操作, 編集の受け付け};

fn キーを押した出来事を作る(修飾キー: Modifiers, キー: Key) -> Event {
    Event::Key {
        key: キー,
        physical_key: Some(キー),
        pressed: true,
        repeat: false,
        modifiers: 修飾キー,
    }
}

// 文字の入力欄が焦点を持つ描画を重ねて文字を打っている最中にした後、最後の描画へキーの出来事を渡し、取り出した操作と入力欄へ残ったキーの押し下げの数を返す。
fn 文字を打っている最中に押す(出来事の列: Vec<Event>) -> (Vec<画面から求めた操作>, usize) {
    let eguiの本体 = egui::Context::default();
    let mut 押された順の操作の列 = 押された順の画面から求めた操作List::empty();
    let 宣言list = エディターの操作の宣言List::from名乗りlist(Arc::new(
        ファイルを映すパネルの名乗りList::try_from名乗りlist(Vec::new()).unwrap_or_else(|エラー| panic!("名乗りを1つも登録しないListを作れなかった: {エラー}")),
    ));
    let mut 入力欄の文字列 = String::new();
    let mut 残ったキーの数 = 0;
    for 何回目 in 0..3 {
        let 渡す出来事 = if 何回目 == 2 { 出来事の列.clone() } else { Vec::new() };
        let _ = eguiの本体.run(
            egui::RawInput {
                events: 渡す出来事,
                ..egui::RawInput::default()
            },
            |eguiの本体| {
                押された順の操作の列.この描画のキーを照合して操作を積む(eguiの本体, &宣言list, true, 再生の有無::持たない, 編集の受け付け::いつでも受け付ける);
                残ったキーの数 += eguiの本体.input(|入力| 入力.events.iter().filter(|出来事| matches!(出来事, Event::Key { pressed: true, .. })).count());
                let _ = egui::CentralPanel::default().show(eguiの本体, |ui| {
                    let 反応 = ui.text_edit_singleline(&mut 入力欄の文字列);
                    if 何回目 == 0 {
                        反応.request_focus();
                    }
                });
                押された順の操作の列.描いた後の文字の入力を書き留める(eguiの本体);
            },
        );
    }
    (押された順の操作の列.take操作list(), 残ったキーの数)
}

// 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」
#[test]
fn 文字や数を打っている最中は単独のキーが入力欄の操作になりctrlの取り消しとやり直しだけが効く() {
    let 単独のキー = [
        Key::W,
        Key::A,
        Key::S,
        Key::D,
        Key::Q,
        Key::E,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Num1,
        Key::Num8,
        Key::F,
        Key::R,
        Key::OpenBracket,
        Key::CloseBracket,
        Key::Delete,
        Key::Z,
        Key::X,
        Key::C,
    ];
    let mut 出来事の列: Vec<_> = 単独のキー.iter().map(|キー| キーを押した出来事を作る(Modifiers::NONE, *キー)).collect();
    出来事の列.push(キーを押した出来事を作る(Modifiers::COMMAND, Key::Z));
    出来事の列.push(キーを押した出来事を作る(Modifiers::COMMAND, Key::Y));
    let (操作, 入力欄へ残ったキーの数) = 文字を打っている最中に押す(出来事の列);
    assert_eq!(操作, vec![画面から求めた操作::履歴(履歴の操作::取り消す), 画面から求めた操作::履歴(履歴の操作::やり直す)]);
    assert_eq!(入力欄へ残ったキーの数, 単独のキー.len(), "入力欄が受けるはずの単独のキーをショートカットとして取り出した");
}
