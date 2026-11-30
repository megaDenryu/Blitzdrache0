//! カタログのウインドウ。UIだけを提示するアプリのウインドウと、UIの描画の予定を持つ。描くかを決める規則は `UIの描画の予定` が持ち、ここは出来事と描画の結果を `UIの描画の予定` へ渡し、その答えをイベントループへ伝える。
//! 時刻は受け手が渡す。この型は時計を読まない。

use std::time::Instant;

use blitz_display::アプリのウインドウdef::{UIだけを描くアプリのウインドウ, UI入力の扱い};
use blitz_display::uiの描画の予定def::{UIの描画の予定, 前の描画から空ける間隔, 描画の終わり方, 次の描画の時期Result, 表示の周期};
use blitz_editor_view::画面のデザイン;
use winit::{event::WindowEvent, event_loop::ActiveEventLoop, window::WindowId};

use crate::カタログerrordef::カタログError;
use crate::カタログの操作def::カタログの操作;
use crate::カタログの画面def::カタログの画面;

pub(crate) struct カタログのウインドウ {
    表示: UIだけを描くアプリのウインドウ,
    uiの描画の予定: UIの描画の予定,
}

impl カタログのウインドウ {
    pub(crate) fn try_fromイベントループと最初のデザイン(イベントループ: &ActiveEventLoop, 最初のデザイン: 画面のデザイン) -> Result<Self, カタログError> {
        let 表示 = crate::カタログ用の表示を作る::try_表示を作る(イベントループ, 最初のデザイン)?;
        let 間隔 = 前の描画から空ける間隔::from表示の周期(表示の周期::fromウィンドウのモニタ(表示.メインのウインドウ()));
        Ok(Self {
            表示,
            uiの描画の予定: UIの描画の予定::from前の描画から空ける間隔(間隔),
        })
    }

    pub(crate) fn 識別子(&self) -> WindowId {
        self.表示.メインのウインドウ().id()
    }

    pub(crate) fn 再描画を求める(&mut self) {
        self.uiの描画の予定.on描画を求められた();
    }

    /// 画面のデザインを選んだとき、選んだデザインのテーマを egui の本体へ当て直す。部品の描き手と枠の描き手は、画面を作るときにデザインから当て直す。
    pub(crate) fn テーマを当てる(&self, デザイン: 画面のデザイン) {
        デザイン.toテーマ().適用する(self.表示.eguiの本体());
    }

    pub(crate) fn 出来事を渡す(&mut self, 出来事: &WindowEvent, 今: Instant) {
        let 応答 = self.表示.uiへウインドウの出来事を渡す(出来事, UI入力の扱い::渡す);
        if matches!(出来事, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            self.表示.提示寸法の変更を通知する();
            self.uiの描画の予定.on寸法か倍率が変わった();
        }
        self.uiの描画の予定.on_uiの再描画の要求を受けた(応答.再描画の要求(), 今);
    }

    pub(crate) fn try_render画面(&mut self, mut 画面: カタログの画面<'_>, 今: Instant) -> Result<Vec<カタログの操作>, カタログError> {
        self.uiの描画の予定.on描画を始めた();
        let 成果 = self.表示.try_ui描画データを作る(&mut 画面).map_err(|理由| 理由.into応答と原因().1)?;
        let uiの要求 = 成果.再描画の要求();
        let (応答, データ) = 成果.into応答と描画データ();
        let 結果 = self.表示.レンダラーmut().try_uiだけを描いて提示する(&データ, &[])?;
        self.uiの描画の予定.on描画を終えた(描画の終わり方::from_uiだけの描画の結果(&結果), uiの要求, 今);
        Ok(応答.into操作())
    }

    pub(crate) fn 待機する(&mut self, イベントループ: &ActiveEventLoop, 今: Instant) {
        let 時期 = self.uiの描画の予定.次の描画の時期(次の描画の時期Result::予定なし, 今);
        if 時期.直ちに描くか() {
            self.表示.メインのウインドウ().request_redraw();
        }
        イベントループ.set_control_flow(時期.toイベントループの流れ());
    }
}
