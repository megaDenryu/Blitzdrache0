//! 履歴の操作: 利用者がキーで求めた、開いている文書の操作の履歴を取り消す・やり直すの2つの操作と、そのキーの受け取り。
//!
//! 文書の操作(新しく作る・開く・保存する・閉じる)と別の列挙にするのは、こちらが開いた編集文書の履歴を動かす操作であり、文書の開閉を通らないためである。
//! キーは文書の操作と同じく egui の入力から読む。入力欄に焦点があっても、文書の取り消しとして効く(操作と保存の約束の「取り消しとやり直し」)。
//! 参照: `_doc/設計/ネイティブ版エディターの操作と保存.md`「操作の対応表」「取り消しとやり直し」。

use blitz_design::{M不変データ, M値オブジェクト};
use egui::{Key, KeyboardShortcut, Modifiers};

/// 履歴の操作とは、利用者が求めた、開いている文書の直前の操作を取り消すか、取り消した操作をやり直すかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 履歴の操作 {
    /// Ctrl+Z。直前の操作を取り消す。
    取り消す,
    /// Ctrl+Shift+Z か Ctrl+Y。取り消した操作をやり直す。
    やり直す,
}

impl M不変データ for 履歴の操作 {}
impl M値オブジェクト for 履歴の操作 {}

/// 操作と、それを求めるキーの組み合わせ。Ctrl+Shift+Z を Ctrl+Z より先に取り出す。Ctrl+Z の組み合わせが Shift を足した押し方にも当たりうるためである。
const 操作とキーの対応: [(履歴の操作, KeyboardShortcut); 3] = [
    (履歴の操作::やり直す, KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z)),
    (履歴の操作::やり直す, KeyboardShortcut::new(Modifiers::COMMAND, Key::Y)),
    (履歴の操作::取り消す, KeyboardShortcut::new(Modifiers::COMMAND, Key::Z)),
];

impl 履歴の操作 {
    /// この描画の egui の入力から、押されたキーの組み合わせが求める操作を取り出して列の後ろへ足す。取り出したキーは egui の入力から消し、ほかの部品へ届けない。
    pub(crate) fn 押されたキーから集める(eguiの本体: &egui::Context, 集めた操作: &mut Vec<Self>) {
        eguiの本体.input_mut(|入力| {
            for (操作, キー) in &操作とキーの対応 {
                while 入力.consume_shortcut(キー) {
                    集めた操作.push(*操作);
                }
            }
        });
    }
}
