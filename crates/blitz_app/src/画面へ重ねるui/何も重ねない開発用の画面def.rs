//! @explain @purpose 何も重ねない開発用の画面。本番の実行ファイルのように、開発用の画面が差し込まれない起動が使う、開発用の画面の1つの実装である。
//! 開発用の画面が無いことは、本番の起動の常の状態であり、取り出して分岐する例外ではない。そのため、本体は「無い」を欄の不在で表さず、重ねない画面を常に1つ持つ。

use winit::event::WindowEvent;

use super::{表示設定の操作, 開発用の画面, 開発用の画面の材料};

pub(crate) struct 何も重ねない開発用の画面;

impl 開発用の画面 for 何も重ねない開発用の画面 {
    fn 重ねるか(&self) -> bool {
        false
    }

    fn onメインのウインドウのイベント(&mut self, _イベント: &WindowEvent) {}

    fn on描画機会の始まり(&mut self) {}

    // @contract @explain 重ねないため本体は呼ばない。呼ばれても何も描かず、操作も返さない。
    fn render画面(&mut self, _コンテキスト: &egui::Context, _材料: &開発用の画面の材料) -> Vec<表示設定の操作> {
        Vec::new()
    }
}
