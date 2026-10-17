//! 文字の入力とファイルの有無による照合の試験。文字を打っている最中は Ctrl を伴う近道だけを当ててほかのキーを入力欄へ残すことと、打っていないあいだは視点を動かすキーと数字キーを部品へ残さないことと、ファイルを開いていなければ道具の操作を当てずファイルの操作は当てることと、説明書の挙げる単独のキーを打っている最中に全部入力欄へ残すことと、Alt を押しながらの数字キーで編集モードを選ばないことと、焦点のあるつまみへ矢印キーを届けないことを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。

use egui::{Key, Modifiers};

use super::キーの照合test準備::{押した, 照合する, 開いていて打っていない};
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
    let (操作, 残り) = 開いていて打っていない(vec![押した(Modifiers::NONE, Key::W), 押した(Modifiers::SHIFT, Key::ArrowLeft), 押した(Modifiers::NONE, Key::Num9), 押した(Modifiers::NONE, Key::B)]);
    assert_eq!(操作, Vec::new());
    assert_eq!(残り, 1, "視点を動かすキーと数字キーだけを消し、ほかのキーは残す");
}

#[test]
fn ファイルを開いていなければ道具の操作を当てずファイルの操作は当てる() {
    let (操作, 残り) = 照合する(vec![押した(Modifiers::NONE, Key::Delete), 押した(Modifiers::COMMAND, Key::O)], 文字の入力の状態::打っていない, false);
    assert_eq!(操作, vec![画面から求めた操作::ファイル(ファイルの操作::開く)]);
    assert_eq!(残り, 1);
}

// 参照: 説明書 2.5(打っている最中は、W・A・S・D・Q・E・矢印キー・数字キー・F・R・[・]・Delete が、入力欄への文字や欄の中の操作として働き、近道として効かない。Ctrl+Z と Ctrl+Y は、打っている最中もファイルの取り消しとやり直しとして効く)。
#[test]
fn 打っている最中は説明書の挙げる単独のキーを全部入力欄へ残しctrlの取り消しとやり直しだけを当てる() {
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
    ];
    let mut 出来事の列: Vec<_> = 単独のキー.iter().map(|キー| 押した(Modifiers::NONE, *キー)).collect();
    出来事の列.push(押した(Modifiers::COMMAND, Key::Z));
    出来事の列.push(押した(Modifiers::COMMAND, Key::Y));
    let (操作, 残り) = 照合する(出来事の列, 文字の入力の状態::文字か数を打っている最中, true);
    assert_eq!(操作, vec![画面から求めた操作::履歴(履歴の操作::取り消す), 画面から求めた操作::履歴(履歴の操作::やり直す)]);
    assert_eq!(残り, 単独のキー.len(), "打っている最中に入力欄が受けるはずの単独のキーを近道として取り出した");
}

// 参照: 説明書 4.1(Alt を押しても編集モードは移らない)と 2.5(Ctrl・Shift・Alt の組み合わせが完全に一致したときだけ操作を行う)。
#[test]
fn altを押しながらの数字キーは編集モードを選ばない() {
    let (操作, 残り) = 開いていて打っていない(vec![押した(Modifiers::ALT, Key::Num1), 押した(Modifiers::ALT, Key::Num6)]);
    assert_eq!(操作, Vec::new(), "Alt を押しながらの数字キーで編集モードを選んだ");
    assert_eq!(残り, 0, "打っていないあいだの数字キーを部品へ届けた");
}

// 参照: 説明書 2.5(打っている最中でないとき、エディターは矢印キーと数字キーをパネルの部品(つまみなど)へ渡さない。したがって、つまみを触った直後に矢印キーを押しても、つまみの値は変わらない)。
// 対照として、近道の照合を通さずに同じキーを渡すとつまみの値が変わることを確かめ、照合がキーを止めたことを示す。
#[test]
fn つまみに焦点があっても打っていなければ矢印キーでつまみの値は変わらない() {
    let 照合を通した値 = 焦点のあるつまみへ右の矢印キーを押した後の値(true);
    let 照合を通さない値 = 焦点のあるつまみへ右の矢印キーを押した後の値(false);
    assert_ne!(照合を通さない値, 1.0, "試験の前提: 焦点のあるつまみは右の矢印キーで値を変える");
    assert_eq!(照合を通した値, 1.0, "つまみに焦点があるときに矢印キーがつまみの値を変えた");
}

// 1回目の描画でつまみに焦点を求め、2回目の描画で右の矢印キーを渡し、つまみを描く前に近道の照合を通すかを選んで、描いた後のつまみの値を返す。
fn 焦点のあるつまみへ右の矢印キーを押した後の値(照合を通すか: bool) -> f32 {
    let eguiの本体 = egui::Context::default();
    let mut 値 = 1.0_f32;
    let mut 列 = super::押された順の画面から求めた操作の列::empty();
    for 何回目 in 0..2 {
        let 出来事の列 = if 何回目 == 0 { Vec::new() } else { vec![押した(Modifiers::NONE, Key::ArrowRight)] };
        let 入力 = egui::RawInput {
            events: 出来事の列,
            ..egui::RawInput::default()
        };
        let _ = eguiの本体.run(入力, |本体| {
            if 照合を通すか {
                列.この描画のキーを積む(本体, true);
            }
            let _ = egui::CentralPanel::default().show(本体, |ui| {
                let 反応 = ui.add(egui::Slider::new(&mut 値, 0.0..=10.0).step_by(1.0));
                if 何回目 == 0 {
                    反応.request_focus();
                }
            });
        });
    }
    値
}
