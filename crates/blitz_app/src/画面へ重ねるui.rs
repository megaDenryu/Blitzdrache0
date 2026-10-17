//! 画面へ重ねるUI(egui)のゲームの側(判断31〜34)。ゲームの画面と開発パネルの中身・表示の有無・フレーム時間を持つ。
//! eguiとwinitの統合とUI描画データへの変換はアプリのウインドウ(`blitz_display::アプリのウインドウdef`)が持ち、blitz_renderは自前のUI描画語彙のみを知る(判断32)。
//! 重ねる中身は開発パネルが`panel`にある。開発パネルはF3で表示を切り替え、既定は非表示、`--dev-ui`で起動時から表示する。
//! 重ねるものが1つも無いフレームはeguiを一切実行しない。

#[path = "画面へ重ねるui/panel.rs"]
mod panel;
#[path = "画面へ重ねるui/ゲームの画面.rs"]
mod ゲームの画面;
#[path = "画面へ重ねるui/ゲームの計器の面.rs"]
mod ゲームの計器の面;
#[path = "画面へ重ねるui/フォントの準備.rs"]
mod フォントの準備;
#[path = "画面へ重ねるui/フレーム時間計測def.rs"]
mod フレーム時間計測def;
#[path = "画面へ重ねるui/画面へ重ねる内容def.rs"]
mod 画面へ重ねる内容def;
#[path = "画面へ重ねるui/表示設定def.rs"]
mod 表示設定def;
#[path = "画面へ重ねるui/表示設定の操作def.rs"]
mod 表示設定の操作def;

#[path = "画面へ重ねるui/stats.rs"]
pub(crate) mod stats;

pub(crate) use ゲームの画面::ゲーム画面の表示内容;
pub(crate) use 画面へ重ねる内容def::{画面へ重ねる内容, 開発パネルの表示内容};
pub(crate) use 表示設定def::表示設定;
pub(crate) use 表示設定の操作def::表示設定の操作;

use blitz_display::アプリのウインドウdef::UI入力の扱い;
use フレーム時間計測def::フレーム時間計測;

pub(crate) struct 画面へ重ねるUI {
    フレーム時間: フレーム時間計測,
    開発パネルを表示するか: bool,
}

impl 画面へ重ねるUI {
    // 日本語のフォントをアプリのウインドウのeguiへ足す。eguiとwinitの統合はアプリのウインドウが持つ。
    pub(crate) fn new(コンテキスト: &egui::Context, 開発パネルの初期表示: bool) -> Self {
        フォントの準備::日本語フォントを追加する(コンテキスト);
        Self {
            フレーム時間: フレーム時間計測::new(),
            開発パネルを表示するか: 開発パネルの初期表示,
        }
    }

    pub(crate) fn 開発パネルの表示を切り替える(&mut self) {
        self.開発パネルを表示するか = !self.開発パネルを表示するか;
    }

    pub(crate) fn 開発パネルを表示するか(&self) -> bool {
        self.開発パネルを表示するか
    }

    // eguiが消費したイベントは呼び出し元(入力層)へ渡さない。開発パネルを表示していないフレームは
    // eguiがマウスもキーも受け取らないため、イベントをeguiへ渡さない(消費しない)。ゲームの画面はキー操作を1つも持たず、
    // 操作は共通入力層が確定するため、この判定は開発パネルの表示だけで決まる。
    pub(crate) fn ui入力の扱い(&self) -> UI入力の扱い {
        if self.開発パネルを表示するか { UI入力の扱い::渡す } else { UI入力の扱い::渡さない }
    }

    // このフレームのCPU側経過時間を記録し、更新後の移動平均(ミリ秒)を返す。
    pub(crate) fn フレーム時間を記録する(&mut self) -> f64 {
        self.フレーム時間.記録する()
    }
}
