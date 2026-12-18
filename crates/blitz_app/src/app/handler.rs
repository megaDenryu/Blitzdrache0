//! @explain @see `ApplicationHandler` 実装。winit所有ループ(パターンA)の受け口。参照: `_doc/設計/イベントループとフレームペーシング.md`
//! メインのウインドウの出来事は、eguiが消費したかを確認した後で、差し込まれた開発用の画面へ1回知らせる。
//! 起動時に1回だけ走る生成と格納は`resume`にある。

#[path = "handler/resume.rs"]
mod resume;
#[path = "handler/メインでないウインドウの出来事.rs"]
mod メインでないウインドウの出来事;

use super::アプリ;
use super::イベントループの終わり方def::イベントループの終わり方Kind;

use blitz_render::提示画像の中の物理画素の位置;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

impl ApplicationHandler for アプリ {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // @explain 2度目以降の`resumed`で何もしないことは、`resume`が起動時に一度だけ使う設定を消費したかどうかが決める。
        self.起動時に組み上げてアプリへ収める(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        // @contract @explain ゲームのウインドウ以外のイベントは受けない。ゲームはウインドウを1つしか作らない。二つのウインドウの検証計画の2つ目のウインドウの出来事は、寸法の変更だけをレンダラーへ渡して終える。
        if self.段階.ゲームのウインドウを見る().is_some_and(|ゲームのウインドウ| ゲームのウインドウ.表示().メインのウインドウ().id() != window_id) {
            self.メインでないウインドウの出来事を受ける(event_loop, window_id, &event);
            return;
        }
        let egui消費済みか = self.段階.ゲームのウインドウmut().is_some_and(|ゲームのウインドウ| ゲームのウインドウ.uiがwinitイベントを消費したか(&event));
        if let Some(ゲームのウインドウ) = self.段階.ゲームのウインドウmut() {
            ゲームのウインドウ.開発用の画面へウインドウの出来事を知らせる(&event);
        }

        // @contract @explain 入力層はwinitイベントを蓄積するだけで、以降のmatchが既存の責務を続ける（カメラの操作意図への写像は`入力状態`内部で完結し、blitz_engineはwinitを知らない）。eguiが消費したイベント(ポインタ/キーボードがUI操作中)はカメラ入力へ流さない。
        if !egui消費済みか {
            self.入力状態.winitイベントを取り込む(&event, 提示画像の中の物理画素の位置::左上の角());
        }

        match event {
            WindowEvent::RedrawRequested => self.一フレーム実行する(event_loop),
            WindowEvent::Resized(_) => {
                if let Some(ゲームのウインドウ) = self.段階.ゲームのウインドウmut() {
                    ゲームのウインドウ.表示mut().提示寸法の変更を通知する();
                }
            }
            WindowEvent::CloseRequested => {
                // @contract 実行が先に閉じた後に届いた閉じる要求は、先の終わり方を上書きしない。
                self.終わり方の記録.終わり方を記録してイベントループを閉じる(event_loop, イベントループの終わり方Kind::閉じられた);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(ゲームのウインドウ) = self.段階.ゲームのウインドウを見る() {
            ゲームのウインドウ.表示().メインのウインドウ().request_redraw();
        }
    }
}
