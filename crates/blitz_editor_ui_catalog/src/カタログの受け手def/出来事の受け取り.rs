// winit のトレイト実装を分離する。UIだけを描くウインドウ1つの出来事を受け、描く前に時刻を状態へ渡し、描いた後に画面が求めた操作を当てる。
use std::time::Instant;

use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop, window::WindowId};

use super::カタログの受け手;
use crate::カタログのウインドウdef::カタログのウインドウ;
use crate::カタログの状態def::カタログの状態;
use crate::カタログの操作def::カタログの操作;

impl ApplicationHandler for カタログの受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if self.ウインドウ.is_some() {
            return;
        }
        match カタログのウインドウ::try_開く(イベントループ, self.状態.デザイン()) {
            Ok(ウインドウ) => self.ウインドウ = Some(ウインドウ),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }

    fn window_event(&mut self, イベントループ: &ActiveEventLoop, 識別子: WindowId, 出来事: WindowEvent) {
        let Some(ウインドウ) = self.ウインドウ.as_mut() else { return };
        if ウインドウ.識別子() != 識別子 {
            return;
        }
        let 今 = Instant::now();
        ウインドウ.出来事を渡す(&出来事, 今);
        match 出来事 {
            WindowEvent::CloseRequested => {
                self.ウインドウ = None;
                イベントループ.exit();
            }
            WindowEvent::RedrawRequested => {
                self.状態.update描く前の時刻(今);
                match ウインドウ.try_描く(self.状態.画面(), 今) {
                    Ok(操作list) => 操作を当てる(&mut self.状態, ウインドウ, 操作list),
                    Err(理由) => self.失敗して終える(イベントループ, 理由),
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウインドウ) = self.ウインドウ.as_mut() {
            ウインドウ.待機する(イベントループ, Instant::now());
        }
    }
}

// 画面が求めた操作を、状態へ当てる。画面のデザインを選んだときは、テーマも当て直す。操作があれば、次の描画を求める。
fn 操作を当てる(状態: &mut カタログの状態, ウインドウ: &mut カタログのウインドウ, 操作list: Vec<カタログの操作>) {
    if 操作list.is_empty() {
        return;
    }
    for 操作 in 操作list {
        状態.apply操作(操作);
        if let カタログの操作::デザインを選んだ(デザイン) = 操作 {
            ウインドウ.テーマを当てる(デザイン);
        }
    }
    ウインドウ.再描画を求める();
}
