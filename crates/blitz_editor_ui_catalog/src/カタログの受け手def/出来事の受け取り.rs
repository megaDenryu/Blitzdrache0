// winit のトレイト実装を分離する。UIだけを描くウインドウ1つの出来事を受け、描くときに状態を進めて画面を作らせ、画面が求めた操作を当てさせる。
use std::time::Instant;

use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop, window::WindowId};

use super::カタログの受け手;
use super::受け手の段階;
use crate::カタログのウインドウdef::カタログのウインドウ;

impl ApplicationHandler for カタログの受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if !self.段階.未起動か() {
            return;
        }
        match カタログのウインドウ::try_fromイベントループと最初のデザイン(イベントループ, self.状態.デザイン()) {
            Ok(ウインドウ) => self.段階 = 受け手の段階::動作中(Box::new(ウインドウ)),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }

    fn window_event(&mut self, イベントループ: &ActiveEventLoop, 識別子: WindowId, 出来事: WindowEvent) {
        let Some(ウインドウ) = self.段階.動作中のウインドウmut() else { return };
        if ウインドウ.識別子() != 識別子 {
            return;
        }
        let 今 = Instant::now();
        ウインドウ.出来事を渡す(&出来事, 今);
        match 出来事 {
            WindowEvent::CloseRequested => {
                self.段階 = 受け手の段階::閉じた;
                イベントループ.exit();
            }
            WindowEvent::RedrawRequested => self.描いて操作を当てる(イベントループ, 今),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウインドウ) = self.段階.動作中のウインドウmut() {
            ウインドウ.待機する(イベントループ, Instant::now());
        }
    }
}
