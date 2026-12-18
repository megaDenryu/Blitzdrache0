//! @explain @purpose そのフレームに画面へ重ねるものと、それを描く順。担当するのは、ゲームの画面が要る値と開発用の画面が要る値を
//! 1つにまとめて運ぶことと、重ねる順を決めることと、開発用の画面が返した編集結果を操作として返すことである。
//! eguiとwinitの統合そのものはアプリのウインドウが持つ。
//!
//! 2つを別々の引数で受け取らないのは、重ねるものが増えるたびに描画データの組み立ての引数が伸びるためである。

use super::{表示設定の操作, 開発用の画面, 開発用の画面の材料};
use blitz_display::アプリのウインドウdef::{UIを描く画面, 再描画の要求, 画面の応答};
use blitz_game_host::renderゲームの画面;
use blitz_world_execution::ホストが使う名前::ゲーム画面の表示内容;

// @contract @explain 開発用の画面を重ねるフレームだけ作る中身。借りた開発用の画面と、その画面へ渡す材料は、重ねるフレームの始めに同時に生まれて同時に消える。
pub(crate) struct 借りた開発用の画面と材料<'a> {
    画面: &'a mut dyn 開発用の画面,
    材料: 開発用の画面の材料,
}

impl<'a> 借りた開発用の画面と材料<'a> {
    pub(crate) fn from画面と材料(画面: &'a mut dyn 開発用の画面, 材料: 開発用の画面の材料) -> Self {
        Self { 画面, 材料 }
    }
}

pub(crate) struct 画面へ重ねる内容<'a> {
    借りた開発用の画面と材料: Option<借りた開発用の画面と材料<'a>>,
    ゲーム画面: Option<ゲーム画面の表示内容>, // ゲームを遊ばない起動ではNoneであり、eguiはゲームの画面を1つも描かない
}

impl<'a> 画面へ重ねる内容<'a> {
    pub(crate) fn from借りた開発用の画面と材料とゲーム画面(借りた開発用の画面と材料: Option<借りた開発用の画面と材料<'a>>, ゲーム画面: Option<ゲーム画面の表示内容>) -> Self {
        Self {
            借りた開発用の画面と材料, ゲーム画面
        }
    }

    // @contract @explain 重ねるものが1つも無ければ真。真のとき、呼び出し側はwinitの入力を取り出さず、eguiを1度も実行しない。
    pub(crate) fn 重ねるものが無いか(&self) -> bool {
        self.借りた開発用の画面と材料.is_none() && self.ゲーム画面.is_none()
    }
}

impl UIを描く画面 for 画面へ重ねる内容<'_> {
    type 操作 = 表示設定の操作;

    // @purpose 開発用の画面を後に描くのは、ゲームの画面と重なる位置でも計器が読めるようにするためである。
    fn render_ui(&mut self, ctx: &egui::Context) -> 画面の応答<Self::操作> {
        if let Some(表示内容) = &self.ゲーム画面 {
            renderゲームの画面(ctx, ctx.screen_rect(), 表示内容);
        }
        let Some(借りた組) = &mut self.借りた開発用の画面と材料 else {
            return 画面の応答::new(Vec::new(), 再描画の要求::要求なし);
        };
        let 操作 = 借りた組.画面.render画面(ctx, &借りた組.材料);
        画面の応答::new(操作, 再描画の要求::要求なし)
    }
}
