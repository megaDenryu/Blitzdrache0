//! エディターの画面の履歴のボタンの試験。取り消しとやり直しのボタンが発した履歴の操作が、キーで求めた操作と同じ1本のキー操作の列へ、その描画のキーの後ろに積まれることを、egui の入力を渡して画面を実行する形で確かめる。
#![allow(clippy::unwrap_used)]

use egui::{Event, Key, Modifiers, RawInput};
use sengen_egui::ノード;

use super::{エディターの画面, 画面の操作};
use crate::{キー操作, ファイルの操作, 履歴の操作, 道具のパネル};
use blitz_display::表示の据え付けの定義::UIへ描く画面;

// パネルに何も置かない試験の道具。
#[derive(Debug, Clone, Copy)]
struct 何も置かない道具;

impl 道具のパネル for 何も置かない道具 {
    type 変更 = ();

    fn パネルの木を組む(&self) -> ノード<()> {
        ノード::無し
    }

    fn 変更を当てた値(&self, _変更: ()) -> Self {
        *self
    }
}

#[test]
fn 押した履歴のボタンはその描画のキーの後ろへ同じ列に積まれる() {
    let mut 画面 = エディターの画面::生成する(何も置かない道具);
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
        |本体| drop(画面.uiを描く(本体)),
    );

    let 渡した列 = 画面.操作を適用する(vec![画面の操作::履歴のボタンを押した(履歴の操作::取り消す), 画面の操作::履歴のボタンを押した(履歴の操作::やり直す)]);

    assert_eq!(渡した列, vec![キー操作::ファイル(ファイルの操作::保存する), キー操作::履歴(履歴の操作::取り消す), キー操作::履歴(履歴の操作::やり直す)]);
    assert_eq!(画面.操作を適用する(Vec::new()), Vec::new(), "渡した操作は列に残さない");
}
