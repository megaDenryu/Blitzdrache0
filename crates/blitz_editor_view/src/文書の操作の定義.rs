//! 文書の操作: 利用者がキーで求めた、文書を新しく作る・開く・保存する・閉じるの4つの操作と、そのキーの受け取り。
//!
//! キーは egui の入力から読む。層4は winit を知らないが、ウィンドウの出来事はすべて egui へ渡っており、egui はどの欄に焦点があってもキーの出来事を持つためである。
//! 参照: `_doc/設計/ネイティブ版エディターの操作と保存.md`「文書の開閉の手順」。

use blitz_design::{M不変データ, M値オブジェクト};
use egui::{Key, KeyboardShortcut, Modifiers};

/// 文書の操作とは、利用者が求めた、文書を新しく作る・開く・保存する・閉じるのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 文書の操作 {
    /// Ctrl+N。保存先を選んで、高さ0の新しい文書を開く。
    新しく作る,
    /// Ctrl+O。保存した文書を選んで開く。
    開く,
    /// Ctrl+S。開いている文書を保存先へ書く。
    保存する,
    /// Ctrl+W。開いている文書を閉じ、文書の無い状態へ戻る。
    閉じる,
}

impl M不変データ for 文書の操作 {}
impl M値オブジェクト for 文書の操作 {}

/// 4つの操作と、それぞれを求めるキーの組み合わせ。Ctrl は macOS では Command に当たる。
const 操作とキーの対応: [(文書の操作, KeyboardShortcut); 4] = [
    (文書の操作::新しく作る, KeyboardShortcut::new(Modifiers::COMMAND, Key::N)),
    (文書の操作::開く, KeyboardShortcut::new(Modifiers::COMMAND, Key::O)),
    (文書の操作::保存する, KeyboardShortcut::new(Modifiers::COMMAND, Key::S)),
    (文書の操作::閉じる, KeyboardShortcut::new(Modifiers::COMMAND, Key::W)),
];

impl 文書の操作 {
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
