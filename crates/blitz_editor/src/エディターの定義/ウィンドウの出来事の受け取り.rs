//! ウィンドウの出来事の受け取り: 描画の要求と閉じる要求のほかのウィンドウの出来事を、UIとカメラと表示と再描画の方針へ配り、イベントループが眠る前に次の描画を予約する局面。
//! 呼ばれるのは、出来事が届くたびと、イベントループが出来事を配り終えて眠る前である。描画そのものは `一描画の流れ` が持つ。
//!
//! 出来事はすべてUIへ渡す。パネルの操作をeguiが受け取るためである。カメラへ流すかは、欄が1つ前の描画で知らせた様子で決める(手順(9)の契約の2)。

use std::time::Instant;

use blitz_display::表示の据え付けの定義::UI入力の扱い;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};

use super::エディター;
use crate::エディター基盤の画面::シーンビューの欄の直近の様子;
use crate::再描画の方針の定義::次の描画の時期;

impl エディター {
    /// 出来事をUIへ渡し、欄の様子が流すと答えた出来事をカメラへ渡し、描画を続ける理由を再描画の方針へ伝える。
    pub(crate) fn ウィンドウの出来事を受ける(&mut self, 出来事: &WindowEvent) {
        let 今 = Instant::now();
        let 欄 = self.画面.欄の直近の様子();
        let uiの応答 = self.表示.uiへイベントを渡す(出来事, UI入力の扱い::渡す);
        self.方針.uiの要求を受けた(uiの応答.再描画の要求(), 今);
        if self.カメラ.ウィンドウの出来事を受ける(出来事, 欄) {
            self.方針.絵を変える出来事を受けた(今);
        } else if 欄への入力か(出来事, 欄) {
            self.方針.欄への入力を受けた();
        }
        if matches!(出来事, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            self.表示.提示寸法の変更を通知する();
            self.方針.寸法か倍率が変わった(今);
        }
    }

    /// イベントループが眠る前に、次の描画の時期に合わせて描画を求めるか、起きる時刻を決める。画面の確かめは計画の回数を描き終えるまで直ちに描き続ける。
    pub(crate) fn 次の描画を予約する(&self, event_loop: &ActiveEventLoop) {
        let 時期 = if self.進め方.画面を確かめているか() {
            次の描画の時期::直ちに
        } else {
            self.方針.次の描画の時期(Instant::now())
        };
        match 時期 {
            次の描画の時期::直ちに => {
                self.表示.ウィンドウを見る().request_redraw();
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            次の描画の時期::時刻まで待つ(時刻) => event_loop.set_control_flow(ControlFlow::WaitUntil(時刻)),
            次の描画の時期::求めない => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }
}

// 欄へ向かうポインタの押し下げとホイールと、欄が受け取っているキーの入力を、欄への入力とみなす。カメラを動かさない入力でも欄の様子を描き直す。
fn 欄への入力か(出来事: &WindowEvent, 欄: シーンビューの欄の直近の様子) -> bool {
    match 出来事 {
        WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } => 欄.ポインタの入力をシーンビューへ流すか(),
        WindowEvent::KeyboardInput { .. } => 欄.キーの入力をシーンビューへ流すか(),
        _ => false,
    }
}
