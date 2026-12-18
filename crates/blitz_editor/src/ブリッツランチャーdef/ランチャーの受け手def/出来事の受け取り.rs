// @purpose @contract winitのトレイト実装を分離する。ランチャー専用の出来事だけを受け、エディターとWeb配信を作らない。
use super::super::ランチャーのウインドウdef::ランチャーのウインドウ;
use super::super::ランチャーの利用者の出来事def::ランチャーの利用者の出来事;
use super::ランチャーの受け手;
use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop, window::WindowId};

impl ApplicationHandler<ランチャーの利用者の出来事> for ランチャーの受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if self.ウインドウ.is_some() {
            return;
        }
        match ランチャーのウインドウ::try_開く(イベントループ) {
            Ok(ウインドウ) => self.ウインドウ = Some(ウインドウ),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }
    fn window_event(&mut self, イベントループ: &ActiveEventLoop, 識別子: WindowId, 出来事: WindowEvent) {
        let Some(ウインドウ) = self.ウインドウ.as_mut() else { return };
        if ウインドウ.識別子() != 識別子 {
            return;
        }
        ウインドウ.出来事を渡す(&出来事);
        match 出来事 {
            WindowEvent::CloseRequested => {
                self.ウインドウ = None;
                イベントループ.exit();
            }
            WindowEvent::Focused(true) => {
                self.プロジェクト.readし直す();
                ウインドウ.再描画を求める();
            }
            WindowEvent::RedrawRequested => match ウインドウ.try_描く(self.プロジェクト.画面()) {
                Ok(操作list) => {
                    if !操作list.is_empty() {
                        self.プロジェクト.apply操作list(操作list);
                        ウインドウ.再描画を求める();
                    }
                }
                Err(理由) => self.失敗して終える(イベントループ, 理由),
            },
            _ => {}
        }
    }
    fn user_event(&mut self, _イベントループ: &ActiveEventLoop, 出来事: ランチャーの利用者の出来事) {
        // @explain @external ウインドウを開く前(resumed の前)の出来事は、前に出すウインドウが無いため何もしない。開いたウインドウは前面に出る。
        let Some(ウインドウ) = self.ウインドウ.as_mut() else { return };
        match 出来事 {
            ランチャーの利用者の出来事::前に出すよう頼まれた => ウインドウ.前に出す(),
            ランチャーの利用者の出来事::開いているエディターへの頼みが終わった(結果) => {
                self.プロジェクト.on開いているエディターを前に出す頼みが終わった(結果);
                ウインドウ.再描画を求める();
            }
        }
    }
    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウインドウ) = self.ウインドウ.as_mut() {
            ウインドウ.待機する(イベントループ);
        }
    }
}
