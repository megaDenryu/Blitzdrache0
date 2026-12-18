//! @explain @purpose @coupled 画面へ重ねるUI(egui)のゲームの側(判断31〜34)。ゲームの画面の板と、差し込まれた開発用の画面を持つ。ゲームの画面の板を描く関数はホストの部品のクレート(`blitz_game_host`)が持つ。
//! eguiとwinitの統合とUI描画データへの変換はアプリのウインドウ(`blitz_display::アプリのウインドウdef`)が持ち、blitz_renderは自前のUI描画語彙のみを知る(判断32)。
//! 開発用の画面は本体の外にあり、入口の関数へ差し込まれる。差し込まれない起動は、何も重ねない開発用の画面を持つ。本体は開発用の画面の中身を知らず、呼ぶ時点と回数だけを決める(`開発用の画面`)。
//! 重ねるものが1つも無いフレームはeguiを一切実行しない。

#[path = "画面へ重ねるui/フォントの準備.rs"]
mod フォントの準備;
#[path = "画面へ重ねるui/何も重ねない開発用の画面def.rs"]
mod 何も重ねない開発用の画面def;
#[path = "画面へ重ねるui/画面へ重ねる内容def.rs"]
mod 画面へ重ねる内容def;
#[path = "画面へ重ねるui/表示設定def.rs"]
mod 表示設定def;
#[path = "画面へ重ねるui/表示設定の操作def.rs"]
mod 表示設定の操作def;
#[path = "画面へ重ねるui/開発用の画面def.rs"]
mod 開発用の画面def;
#[path = "画面へ重ねるui/開発用の画面の材料def.rs"]
mod 開発用の画面の材料def;

pub(crate) use 何も重ねない開発用の画面def::何も重ねない開発用の画面;
pub(crate) use 画面へ重ねる内容def::{借りた開発用の画面と材料, 画面へ重ねる内容};
pub use 表示設定def::表示設定;
pub use 表示設定の操作def::表示設定の操作;
pub use 開発用の画面def::開発用の画面;
pub use 開発用の画面の材料def::開発用の画面の材料;

use blitz_display::アプリのウインドウdef::UI入力の扱い;
use winit::event::WindowEvent;

pub(crate) struct 画面へ重ねるUI {
    開発用の画面: Box<dyn 開発用の画面>, // 入口の関数へ差し込まれたもの。差し込まれなければ何も重ねない開発用の画面
}

impl 画面へ重ねるUI {
    // @explain 日本語のフォントをアプリのウインドウのeguiへ足す。eguiとwinitの統合はアプリのウインドウが持つ。
    pub(crate) fn new(コンテキスト: &egui::Context, 開発用の画面: Box<dyn 開発用の画面>) -> Self {
        フォントの準備::日本語フォントを追加する(コンテキスト);
        Self { 開発用の画面 }
    }

    // @contract @explain eguiが消費したイベントは呼び出し元(入力層)へ渡さない。開発用の画面を重ねていないフレームは
    // eguiがマウスもキーも受け取らないため、イベントをeguiへ渡さない(消費しない)。ゲームの画面はキー操作を1つも持たず、
    // 操作は共通入力層が確定するため、この判定は開発用の画面を重ねるかだけで決まる。
    pub(crate) fn ui入力の扱い(&self) -> UI入力の扱い {
        if self.開発用の画面.重ねるか() { UI入力の扱い::渡す } else { UI入力の扱い::渡さない }
    }

    // @contract @explain メインのウインドウのイベントを、eguiが消費したかに関わらず開発用の画面へ知らせる。
    pub(crate) fn onメインのウインドウのイベント(&mut self, イベント: &WindowEvent) {
        self.開発用の画面.onメインのウインドウのイベント(イベント);
    }

    // @contract @explain 描画機会の始まりを、重ねるかに関わらず開発用の画面へ知らせる。
    pub(crate) fn on描画機会の始まり(&mut self) {
        self.開発用の画面.on描画機会の始まり();
    }

    // @explain このフレームに重ねる開発用の画面を、書き換えのために貸す。重ねないフレームは無い。
    pub(crate) fn 重ねる開発用の画面mut(&mut self) -> Option<&mut dyn 開発用の画面> {
        if self.開発用の画面.重ねるか() { Some(&mut *self.開発用の画面) } else { None }
    }
}
