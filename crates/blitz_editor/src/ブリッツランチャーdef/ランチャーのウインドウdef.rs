use super::ランチャーerrordef::ランチャーError;
use blitz_display::アプリのウインドウdef::{UI入力の扱い, アプリのウインドウ, 再描画の要求};
use blitz_editor_view::ブリッツランチャーの画面def::{ブリッツランチャーの画面, ランチャーCommand};
use std::time::Instant;
use winit::{
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow},
    window::WindowId,
};

pub(super) struct ランチャーのウインドウ {
    表示: アプリのウインドウ,
    次の描画: Option<Instant>,
}
impl ランチャーのウインドウ {
    pub(super) fn try_開く(イベントループ: &ActiveEventLoop) -> Result<Self, ランチャーError> {
        let 表示 = super::ランチャー用の表示を作る::try_表示を作る(イベントループ)?;
        表示.メインのウインドウ().request_redraw();
        Ok(Self { 表示, 次の描画: None })
    }
    pub(super) fn 識別子(&self) -> WindowId {
        self.表示.メインのウインドウ().id()
    }
    pub(super) fn 再描画を求める(&self) {
        self.表示.メインのウインドウ().request_redraw();
    }

    pub(super) fn 出来事を渡す(&mut self, 出来事: &WindowEvent) {
        let 応答 = self.表示.uiへイベントを渡す(出来事, UI入力の扱い::渡す);
        if matches!(出来事, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            self.表示.提示寸法の変更を通知する();
            self.再描画を求める();
        }
        self.描画を予約する(応答.再描画の要求());
    }
    pub(super) fn try_描く(&mut self, mut 画面: ブリッツランチャーの画面<'_>) -> Result<Vec<ランチャーCommand>, ランチャーError> {
        self.次の描画 = None;
        let 成果 = self.表示.try_ui描画データを作る(&mut 画面).map_err(|理由| 理由.into応答と原因().1)?;
        self.描画を予約する(成果.再描画の要求());
        let (応答, データ) = 成果.into応答と描画データ();
        match self.表示.レンダラーmut().try_uiだけを描いて提示する(&データ, &[])? {
            blitz_render::UIだけの描画の結果::提示した(_) => {}
            blitz_render::UIだけの描画の結果::見送った(blitz_render::見送り理由::最小化中) => self.次の描画 = None,
            blitz_render::UIだけの描画の結果::見送った(blitz_render::見送り理由::スワップチェーン再構築中 | blitz_render::見送り理由::シーンを描く矩形が提示画像に収まらない) => {
                let 期限 = Instant::now() + std::time::Duration::from_millis(16);
                self.次の描画 = Some(self.次の描画.map_or(期限, |前| 前.min(期限)));
            }
        }
        Ok(応答.into操作())
    }
    fn 描画を予約する(&mut self, 要求: 再描画の要求) {
        match 要求 {
            再描画の要求::要求なし => {}
            再描画の要求::直ちに => self.再描画を求める(),
            再描画の要求::待つ(時間) => {
                let 期限 = Instant::now() + 時間.長さ();
                self.次の描画 = Some(self.次の描画.map_or(期限, |前| 前.min(期限)));
            }
        }
    }
    pub(super) fn 待機する(&mut self, イベントループ: &ActiveEventLoop) {
        match self.次の描画 {
            Some(期限) if 期限 <= Instant::now() => {
                self.次の描画 = None;
                self.再描画を求める();
                イベントループ.set_control_flow(ControlFlow::Wait);
            }
            Some(期限) => イベントループ.set_control_flow(ControlFlow::WaitUntil(期限)),
            None => イベントループ.set_control_flow(ControlFlow::Wait),
        }
    }
}
