// @explain @coupled ランチャーのウインドウ。UIだけを提示するアプリのウインドウと、UIの描画の予定を持つ。描くかを決める規則は `UIの描画の予定` が持ち、ここは出来事と描画の結果を `UIの描画の予定` へ渡し、その答えをイベントループへ伝える。
use super::ランチャーerror::ランチャーError;
use blitz_display::uiの描画の予定def::{UIの描画の予定, 前の描画から空ける間隔, 描画の終わり方, 次の描画の時期Result, 表示の周期};
use blitz_display::アプリのウインドウdef::{UIだけを描くアプリのウインドウ, UI入力の扱い};
use blitz_editor_view::ブリッツランチャーの画面def::{ブリッツランチャーの画面, ランチャーCommand};
use std::time::Instant;
use winit::{event::WindowEvent, event_loop::ActiveEventLoop, window::WindowId};

pub(super) struct ランチャーのウインドウ {
    表示: UIだけを描くアプリのウインドウ,
    uiの描画の予定: UIの描画の予定,
}
impl ランチャーのウインドウ {
    pub(super) fn try_開く(イベントループ: &ActiveEventLoop) -> Result<Self, ランチャーError> {
        let 表示 = super::ランチャー用の表示を作る::try_表示を作る(イベントループ)?;
        let 間隔 = 前の描画から空ける間隔::from表示の周期(表示の周期::fromウインドウのモニタ(表示.メインのウインドウ()));
        Ok(Self {
            表示,
            uiの描画の予定: UIの描画の予定::from前の描画から空ける間隔(間隔),
        })
    }
    pub(super) fn 識別子(&self) -> WindowId {
        self.表示.メインのウインドウ().id()
    }
    pub(super) fn 再描画を求める(&mut self) {
        self.uiの描画の予定.on描画を求められた();
    }
    /// @external @explain 別のランチャーの頼みで、ウインドウを最小化から戻して前に出す。最小化したままでは `focus_window` が何もしないため、先に最小化を解く。
    pub(super) fn 前に出す(&self) {
        let ウインドウ = self.表示.メインのウインドウ();
        ウインドウ.set_minimized(false);
        ウインドウ.focus_window();
    }

    pub(super) fn 出来事を渡す(&mut self, 出来事: &WindowEvent) {
        let 応答 = self.表示.uiへウインドウの出来事を渡す(出来事, UI入力の扱い::渡す);
        if matches!(出来事, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            self.表示.提示寸法の変更を通知する();
            self.uiの描画の予定.on寸法か倍率が変わった();
        }
        self.uiの描画の予定.on_uiの再描画の要求を受けた(応答.再描画の要求(), Instant::now());
    }
    pub(super) fn try_描く(&mut self, mut 画面: ブリッツランチャーの画面<'_>) -> Result<Vec<ランチャーCommand>, ランチャーError> {
        let 描き始めた時刻 = Instant::now();
        self.uiの描画の予定.on描画を始めた();
        let 成果 = self.表示.try_ui描画データを作る(&mut 画面).map_err(|理由| 理由.into応答と原因().1)?;
        let uiの要求 = 成果.再描画の要求();
        let (応答, データ) = 成果.into応答と描画データ();
        let 結果 = self.表示.レンダラーmut().try_uiだけを描いて提示する(&データ, &[])?;
        self.uiの描画の予定.on描画を終えた(描画の終わり方::from_uiだけの描画の結果(&結果), uiの要求, 描き始めた時刻);
        Ok(応答.into操作())
    }
    pub(super) fn 待機する(&mut self, イベントループ: &ActiveEventLoop) {
        let 時期 = self.uiの描画の予定.次の描画の時期(次の描画の時期Result::予定なし, Instant::now());
        if 時期.直ちに描くか() {
            self.表示.メインのウインドウ().request_redraw();
        }
        イベントループ.set_control_flow(時期.toイベントループの流れ());
    }
}
