//! メインでないウインドウの出来事を受ける局面。ゲームはウィンドウを1つしか作らないため、ここへ届くのは二つのウインドウの検証計画が開いた2つ目のウインドウの出来事だけである。
//! イベントごとに呼ばれる`window_event`のうち、ゲームのウインドウ以外の出来事だけを受け、触れるフィールドはゲームのウインドウとイベントループの終わり方だけである。

use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::app::アプリ;
use crate::app::イベントループの終わり方def::イベントループの終わり方;

impl アプリ {
    // 2つ目のウインドウの出来事を検証の追加の描画先へ渡す。レンダラーが失敗を返したら、終わり方を誤りで終わったと記録してイベントループを閉じる。
    pub(super) fn メインでないウインドウの出来事を受ける(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: &WindowEvent) {
        let Some(ゲームのウインドウ) = self.段階.ゲームのウインドウmut() else {
            return;
        };
        let (追加の描画先, レンダラー) = ゲームのウインドウ.追加の描画先とレンダラーmut();
        if let Err(誤り) = 追加の描画先.try_二つ目のウインドウの出来事を受ける(window_id, event, レンダラー) {
            イベントループの終わり方::誤りで終わった(誤り).記録する(&mut self.イベントループの終わり方);
            event_loop.exit();
        }
    }
}
