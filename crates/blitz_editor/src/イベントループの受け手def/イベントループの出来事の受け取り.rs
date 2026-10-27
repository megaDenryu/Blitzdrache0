//! イベントループの出来事の受け取り: winit の `ApplicationHandler` の実装。ウィンドウの出来事をウィンドウの状態へ、利用者の出来事(届いた Web の要求と、画面なしの起動の終わりの知らせ)を Web配信へ配る。
//! トレイトの実装を型の固有のメソッドと分けて置く(`.claude/規約/コード/分割.md`「切り出しの根拠義務」の1)。
//! エディターが開いた直後に、開く前に起きた失敗(保存した設定を読めなかったこと・ゲートウェイを起動できなかったこと)をお知らせの帯へ出す。

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use super::イベントループの受け手;
use crate::エディターの利用者の出来事def::エディターの利用者の出来事;

impl ApplicationHandler<エディターの利用者の出来事> for イベントループの受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.on再開(イベントループ);
        }
        self.出していない失敗を出す();
    }

    fn window_event(&mut self, イベントループ: &ActiveEventLoop, ウィンドウの識別子: WindowId, ウィンドウの出来事: WindowEvent) {
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.onウィンドウの出来事(イベントループ, ウィンドウの識別子, ウィンドウの出来事);
        }
    }

    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.on待機に入る前(イベントループ);
        }
    }

    fn user_event(&mut self, イベントループ: &ActiveEventLoop, 出来事: エディターの利用者の出来事) {
        match 出来事 {
            エディターの利用者の出来事::要求が届いた(届いた) => self.web配信.受けて返す(届いた),
            // 保存していない変更は捨てる。保存は明示の操作である。
            エディターの利用者の出来事::終える => {
                self.web配信.止める();
                イベントループ.exit();
            }
        }
    }
}
